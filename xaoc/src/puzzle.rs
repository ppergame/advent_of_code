use crate::auth::{current_token, Token};
use crate::last_run::LastRun;
use crate::runner::Sample;
use crate::{client, setup_dir, write_json_atomic, Day, Part, Year};
use anyhow::{anyhow, bail, Context, Result};
use regex::Regex;
use reqwest::header::COOKIE;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs::{create_dir_all, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

lazy_static::lazy_static! {
    static ref TITLE_RE: Regex = Regex::new(r"--- (Day \d+?: .*?) ---").unwrap();
    static ref MAIN_RE: Regex = Regex::new(r"(?i)(?s)<main>(.*)</main>").unwrap();
    static ref ARTICLE_RE: Regex = Regex::new(r#"(?s)<article class="day-desc">(.*?)</article>"#).unwrap();
    static ref CODE_RE: Regex = Regex::new(r"(?s)<code>(.+?)</code>").unwrap();
    static ref PRE_RE: Regex = Regex::new(r"(?s)<pre><code>(.+?)</code></pre>").unwrap();
    static ref ANSWER_GUESS_RE: Regex =
        Regex::new(r"<code><em>([^<]+)</em></code>|<em><code>([^<]+)</code></em>").unwrap();
    // Only tags AoC actually uses inside <code>; samples contain literal `<`.
    static ref TAG_RE: Regex = Regex::new(r"</?(?:em|span)\b[^>]*>").unwrap();
}

#[derive(Serialize, Deserialize)]
pub struct Puzzle {
    pub title: String,
    /// Full puzzle page HTML.
    #[serde(default)]
    pub text: String,
}

/// Contents of a `<code>` element as plain text: tags (sample highlighting) stripped,
/// entities decoded, trailing newlines dropped.
fn code_text(html: &str) -> String {
    let stripped = TAG_RE.replace_all(html, "");
    html_escape::decode_html_entities(&stripped)
        .trim_end_matches('\n')
        .to_string()
}

impl Puzzle {
    /// One article per unlocked part.
    fn article(&self, part: Part) -> Option<&str> {
        let idx = part as usize;
        ARTICLE_RE
            .captures_iter(&self.text)
            .nth(idx)
            .map(|c| c.get(1).unwrap().as_str())
    }

    pub fn has_part2(&self) -> bool {
        self.article(Part::Two).is_some()
    }

    /// `idx`th `<code>` element across the whole page. Legacy `sample_idx` addressing.
    pub fn code(&self, idx: usize) -> Option<String> {
        let cap = CODE_RE.captures_iter(&self.text).nth(idx)?;
        Some(code_text(cap.get(1)?.as_str()))
    }

    /// Heuristic: the first `<pre><code>` block in the part's text is the sample, and the
    /// last highlighted `<code><em>` is its answer. Often wrong; meant to be edited.
    pub fn guess_sample(&self, part: Part) -> Option<Sample> {
        let article = self.article(part)?;
        let input = code_text(PRE_RE.captures(article)?.get(1)?.as_str());
        let expected = ANSWER_GUESS_RE.captures_iter(article).last().map(|c| {
            let m = c.get(1).or_else(|| c.get(2)).unwrap();
            html_escape::decode_html_entities(m.as_str()).into_owned()
        });
        Some(Sample { input, expected })
    }

    /// Part's description as terminal text.
    pub fn render(&self, part: Part) -> Result<Option<String>> {
        let Some(article) = self.article(part) else {
            return Ok(None);
        };
        // html2text mangles <pre> into an unclosed backtick; fence samples verbatim instead.
        let mut blocks = vec![];
        let article = PRE_RE.replace_all(article, |c: &regex::Captures| {
            blocks.push(code_text(&c[1]));
            format!("<p>XAOC_PRE_{}</p>", blocks.len() - 1)
        });
        let mut text = html2text::from_read(article.as_bytes(), 80)?;
        for (i, block) in blocks.iter().enumerate() {
            text = text.replace(&format!("XAOC_PRE_{i}"), &format!("```\n{block}\n```"));
        }
        Ok(Some(text))
    }
}

pub struct Run {
    token: Token,
    year: Year,
    day: Day,
    part: Part,
}

impl Run {
    pub fn new(token: Token, year: Year, day: Day, part: Part) -> Result<Self> {
        if year.0 < 2015 {
            bail!("bad year {year}");
        }
        if !(1..=year.days()).contains(&day.0) {
            bail!("bad day {day}");
        }
        Ok(Run {
            token,
            year,
            day,
            part,
        })
    }

    fn puzzle_path(&self) -> Result<PathBuf> {
        let mut base = setup_dir()?;
        base.push(format!("puzzle/{}/{}/info.json", self.year, self.day));
        Ok(base)
    }

    pub fn get_puzzle(&self) -> Result<Puzzle> {
        let puzzle: Puzzle = serde_json::from_reader(File::open(self.puzzle_path()?)?)?;
        Ok(puzzle)
    }

    /// Uses the cache unless it predates part 2 being unlocked.
    pub fn get_or_fetch_puzzle(&self) -> Result<Puzzle> {
        if self.puzzle_path()?.exists() {
            let puzzle = self.get_puzzle()?;
            let stale =
                puzzle.text.is_empty() || (!puzzle.has_part2() && self.part_one_solved()?);
            if !stale {
                return Ok(puzzle);
            }
        }
        self.fetch_puzzle()
    }

    /// Fetches with the session cookie; part 2 text only appears for a logged-in user.
    pub fn fetch_puzzle(&self) -> Result<Puzzle> {
        let page = client()?
            .get(format!(
                "https://adventofcode.com/{}/day/{}",
                self.year, self.day
            ))
            .header(COOKIE, format!("session={}", self.token.token))
            .send()?
            .error_for_status()?
            .text()?;
        self.store_puzzle(page)
    }

    pub fn store_puzzle(&self, page: String) -> Result<Puzzle> {
        let title = TITLE_RE
            .captures(&page)
            .ok_or_else(|| anyhow!("no title in puzzle page"))?
            .get(1)
            .unwrap()
            .as_str();
        let puzzle = Puzzle {
            title: title.to_string(),
            text: page,
        };
        let path = self.puzzle_path()?;
        create_dir_all(path.parent().unwrap())?;
        write_json_atomic(&path, &puzzle)?;
        Ok(puzzle)
    }

    fn part_one_solved(&self) -> Result<bool> {
        let run = Run::new(self.token.clone(), self.year, self.day, Part::One)?;
        Ok(run.answer_path()?.exists())
    }

    fn base(&self) -> Result<PathBuf> {
        let mut base = setup_dir()?;
        base.push(format!(
            "user/{}/{}/{}/",
            self.token.id, self.year, self.day
        ));
        Ok(base)
    }

    fn input_path(&self) -> Result<PathBuf> {
        let mut path = self.base()?;
        path.push("input");
        Ok(path)
    }

    pub fn get_input(&self) -> Result<String> {
        let s = String::from_utf8(std::fs::read(self.input_path()?)?)?;
        let s = s.trim_end_matches('\n');
        Ok(s.to_string())
    }

    pub fn get_or_fetch_input(&self) -> Result<String> {
        let path = self.input_path()?;
        if path.exists() {
            return self.get_input();
        }
        let client = client()?;
        let input = client
            .get(format!(
                "https://adventofcode.com/{}/day/{}/input",
                self.year, self.day
            ))
            .header(COOKIE, format!("session={}", self.token.token))
            .send()?
            .error_for_status()?
            .text()?;
        create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, &input)?;
        Ok(input)
    }

    fn answer_path(&self) -> Result<PathBuf> {
        let mut path = self.base()?;
        path.push(format!("{}/answer", self.part));
        Ok(path)
    }

    pub fn get_answer(&self) -> Result<String> {
        let s = String::from_utf8(std::fs::read(self.answer_path()?)?)?;
        Ok(s)
    }

    fn bad_answers_path(&self) -> Result<PathBuf> {
        let mut path = self.base()?;
        path.push(format!("{}/bad_answers", self.part));
        Ok(path)
    }

    fn is_bad_answer(&self, res: &str) -> Result<bool> {
        let path = self.bad_answers_path()?;
        if !path.exists() {
            return Ok(false);
        }
        for line in BufReader::new(File::open(path)?).lines() {
            if line? == res {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn check_answer(&self, res: &str) -> Result<AnswerStatus> {
        let path = self.answer_path()?;
        if path.exists() {
            let answer = self.get_answer()?;
            if answer == res {
                return Ok(AnswerStatus::Good);
            }
        }
        if self.is_bad_answer(res)? {
            return Ok(AnswerStatus::Bad);
        }
        Ok(AnswerStatus::Unknown)
    }

    /// Returns whether the answer was accepted.
    pub fn submit(&self, res: &str) -> Result<bool> {
        match self.check_answer(res)? {
            AnswerStatus::Good => bail!("answer is good"),
            AnswerStatus::Bad => bail!("answer is bad"),
            AnswerStatus::Unknown => (),
        }
        let client = client()?;
        let params = HashMap::<&str, String>::from_iter([
            ("level", self.part.to_string()),
            ("answer", res.to_string()),
        ]);
        let resp = client
            .post(format!(
                "https://adventofcode.com/{}/day/{}/answer",
                self.year, self.day
            ))
            .header(COOKIE, format!("session={}", self.token.token))
            .form(&params)
            .send()?
            .error_for_status()?
            .text()?;
        let main = MAIN_RE
            .captures(&resp)
            .ok_or_else(|| anyhow!("no <main> in submit response"))?
            .get(1)
            .unwrap()
            .as_str();
        let accepted = main.contains("That's the right answer");
        if main.contains("not the right answer") {
            self.add_bad_answer(res)?;
            println!("added bad answer {res}");
        } else if accepted {
            self.set_answer(res)?;
        }
        let main = html2text::from_read(main.as_bytes(), 80)?;
        println!("\n{main}");
        Ok(accepted)
    }

    fn add_bad_answer(&self, res: &str) -> Result<()> {
        let path = self.bad_answers_path()?;
        create_dir_all(path.parent().unwrap())?;
        let mut f = OpenOptions::new().append(true).create(true).open(path)?;
        writeln!(f, "{res}")?;
        Ok(())
    }

    pub fn set_answer(&self, res: &str) -> Result<()> {
        let path = self.answer_path()?;
        create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, res)?;
        Ok(())
    }
}

pub enum AnswerStatus {
    Good,
    Bad,
    Unknown,
}

pub fn submit(year: Year, day: Day, part: Part, res: &str) -> Result<()> {
    let token = current_token()?;
    let run = Run::new(token, year, day, part)?;
    if run.submit(res)? && part == Part::One {
        show_part2(&run)?;
    }
    Ok(())
}

fn show_part2(run: &Run) -> Result<()> {
    let puzzle = run.fetch_puzzle().context("fetch part 2")?;
    let Some(text) = puzzle.render(Part::Two)? else {
        println!("no part 2 text on the page");
        return Ok(());
    };
    println!("{text}");
    match puzzle.guess_sample(Part::Two) {
        Some(sample) => println!("sample guess:\n{}", sample.macro_entry("p2")),
        None => println!("no sample guess for part 2"),
    }
    Ok(())
}

struct Map {
    path: PathBuf,
    map: HashMap<String, String>,
}

impl Map {
    fn new() -> Result<Self> {
        let path = setup_dir()?.join("map.json");
        let map = if path.exists() {
            serde_json::from_reader(File::open(&path)?)?
        } else {
            HashMap::new()
        };
        Ok(Map { path, map })
    }

    fn write(&self) -> Result<()> {
        write_json_atomic(&self.path, &self.map)
    }
}

pub fn map(res: &str) -> Result<()> {
    let mut map = Map::new()?;
    let ml = std::fs::read_to_string("/tmp/xaoc_multiline").context("read /tmp/xaoc_multiline")?;
    println!("mapping\n{ml}\nto");
    println!("{res}");
    map.map.insert(ml, res.to_string());
    map.write()?;
    Ok(())
}

pub fn unmap() -> Result<()> {
    let mut map = Map::new()?;
    let ml = std::fs::read_to_string("/tmp/xaoc_multiline").context("read /tmp/xaoc_multiline")?;
    println!("unmapping\n{ml}");
    map.map.remove(&ml);
    map.write()?;
    Ok(())
}

pub fn map_get(res: &str) -> Result<Option<String>> {
    let map = Map::new()?;
    Ok(map.map.get(res).map(|s| s.to_string()))
}

/// Submits the latest real-input result for the lowest part without a known answer.
pub fn submit_last() -> Result<()> {
    let last = LastRun::load()?;
    let (year, day) = (Year(last.year), Day(last.day));
    let token = current_token()?;
    let mut unsolved = None;
    for part in [Part::One, Part::Two] {
        let run = Run::new(token.clone(), year, day, part)?;
        if !run.answer_path()?.exists() {
            unsolved = Some(run);
            break;
        }
    }
    let Some(run) = unsolved else {
        bail!("{year} day {day} is already solved");
    };
    let part = run.part;
    if last.token_id != token.id {
        bail!("last run used another account's input");
    }
    let Some(res) = last.answer(part) else {
        bail!("last run of {year} day {day} has no part {part} result: skipped, failed sample, interrupted or still running");
    };
    let modified = std::fs::metadata(&last.source)
        .with_context(|| format!("stat {:?}", last.source))?
        .modified()?;
    if modified > last.started {
        bail!("{:?} changed after the last run started", last.source);
    }
    if res == "0" || res.is_empty() {
        bail!("refusing to submit {res:?}, template stub? Use `xaoc submit {day} {part} <answer>`");
    }
    println!("{year} day {day} part {part}: submitting {res}");
    if run.submit(res)? && part == Part::One {
        show_part2(&run)?;
    }
    Ok(())
}

/// Everything needed to solve a day without looking at solution code: puzzle text,
/// input location, and which parts are solved (answers withheld).
pub fn show(year: Year, day: Day) -> Result<()> {
    let token = current_token()?;
    let run = Run::new(token.clone(), year, day, Part::One)?;
    let puzzle = run.get_or_fetch_puzzle()?;
    let input = run.get_or_fetch_input()?;
    // Buffered so `xaoc show | head` doesn't panic on the closed pipe.
    let mut out = format!("# {year} {}\n\n", puzzle.title);
    for part in [Part::One, Part::Two] {
        if let Some(text) = puzzle.render(part)? {
            writeln!(out, "{text}")?;
        }
    }
    for part in [Part::One, Part::Two] {
        let run = Run::new(token.clone(), year, day, part)?;
        let solved = if run.answer_path()?.exists() {
            "solved"
        } else {
            "unsolved"
        };
        writeln!(out, "part {part}: {solved}")?;
    }
    writeln!(
        out,
        "input: {} ({} lines, {} bytes)",
        run.input_path()?.display(),
        input.lines().count(),
        input.len()
    )?;
    for line in input.lines().take(5) {
        let cut: String = line.chars().take(100).collect();
        let more = if cut.len() < line.len() { "…" } else { "" };
        writeln!(out, "  {cut}{more}")?;
    }
    let _ = std::io::stdout().write_all(out.as_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<main><article class="day-desc"><h2>--- Day 1: Test ---</h2>
<p>Inline <code>x</code> first.</p>
<pre><code>a&lt;b
<em>c</em>d
</code></pre>
<p>Answer <code><em>12</em></code>, really <code><em>42</em></code>.</p>
</article><p>Your puzzle answer was <code>42</code>.</p>
<article class="day-desc"><h2 id="part2">--- Part Two ---</h2>
<pre><code>p2</code></pre><p><em><code>7</code></em></p></article></main>"#;

    fn puzzle() -> Puzzle {
        Puzzle {
            title: "t".into(),
            text: PAGE.into(),
        }
    }

    #[test]
    fn guess() {
        let p = puzzle();
        let s = p.guess_sample(Part::One).unwrap();
        assert_eq!(s.input, "a<b\ncd");
        let literal = Puzzle {
            title: "t".into(),
            text: "<code>p=< 9,  1> a<2006:q,m>1</code>".into(),
        };
        assert_eq!(literal.code(0).as_deref(), Some("p=< 9,  1> a<2006:q,m>1"));
        assert_eq!(s.expected.as_deref(), Some("42"));
        let s = p.guess_sample(Part::Two).unwrap();
        assert_eq!((s.input.as_str(), s.expected.as_deref()), ("p2", Some("7")));
        assert!(p.has_part2());
    }

    #[test]
    fn legacy_code_idx() {
        assert_eq!(puzzle().code(0).as_deref(), Some("x"));
        assert_eq!(puzzle().code(1).as_deref(), Some("a<b\ncd"));
    }

    #[test]
    fn macro_entry() {
        let s = Sample::new("\nq\"#x\ny\n", Some("ab".into()));
        assert_eq!(s.input, "q\"#x\ny");
        assert_eq!(
            s.macro_entry("p1"),
            "    p1: [\n        r##\"\nq\"#x\ny\n\"## => \"ab\",\n    ],\n"
        );
        let s = Sample::new("one", Some("5".into()));
        assert_eq!(
            s.macro_entry("p2"),
            "    p2: [\n        r\"one\" => 5,\n    ],\n"
        );
    }
}
