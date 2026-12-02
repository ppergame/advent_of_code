use crate::auth::current_token;
use crate::last_run::LastRun;
use crate::puzzle::{AnswerStatus, Puzzle, Run};
use crate::{client, unlock_time, Day, Part, Year};
use anyhow::{anyhow, bail, Context, Result};
use colored::Colorize;
use regex::Regex;
use reqwest::header::COOKIE;
use std::fmt::Display;
use std::io::Write;
use std::os::unix::prelude::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime};

lazy_static::lazy_static! {
    static ref EXE_RE: Regex = Regex::new(r"^(\d{4})_(\d{1,2})$").unwrap();
    /// `YYYY_N` is the user's solution; `YYYY_N_tag` an agent's.
    static ref SOURCE_RE: Regex = Regex::new(r"^(\d{4})_(\d{1,2})(?:_([a-z0-9]+))?$").unwrap();
    static ref AOC_YEAR_RE: Regex = Regex::new(r"^aoc(20\d\d)$").unwrap();
    static ref ANSWER_RE: Regex = Regex::new(r"Your puzzle answer was <code>(.+?)</code>").unwrap();
}

/// The nearest enclosing `aocYYYY` crate directory.
pub fn crate_dir() -> Result<(Year, PathBuf)> {
    let cwd = std::env::current_dir()?;
    for dir in cwd.ancestors() {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        if let Some(cap) = AOC_YEAR_RE.captures(&name) {
            return Ok((Year(cap[1].parse()?), dir.to_path_buf()));
        }
    }
    bail!("run me inside aoc/aoc20??");
}

/// Highest-numbered `src/bin/YYYY_N.rs` for the year.
pub fn latest_day(dir: &Path, year: Year) -> Result<Option<Day>> {
    let mut latest = None;
    for entry in std::fs::read_dir(dir.join("src/bin"))? {
        let name = entry?.file_name();
        let Some(stem) = name
            .to_string_lossy()
            .strip_suffix(".rs")
            .map(str::to_owned)
        else {
            continue;
        };
        if let Some(cap) = EXE_RE.captures(&stem) {
            if cap[1] == year.to_string() {
                latest = latest.max(Some(cap[2].parse::<u16>()?));
            }
        }
    }
    Ok(latest.map(Day))
}

/// Compile-time location of a solution binary, captured by `xaoc!`.
pub struct Source {
    pub pkg: &'static str,
    pub manifest_dir: &'static str,
    pub file: &'static str,
}

impl Source {
    /// Year, day, source path and whether it's a tagged (agent) solution.
    fn resolve(&self) -> Result<(Year, Day, PathBuf, bool)> {
        let year = AOC_YEAR_RE
            .captures(self.pkg)
            .ok_or_else(|| anyhow!("package {} isn't aocYYYY", self.pkg))?[1]
            .parse()?;
        let path = Path::new(self.manifest_dir).join(self.file);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let cap = SOURCE_RE
            .captures(&stem)
            .ok_or_else(|| anyhow!("{path:?} isn't YYYY_N.rs or YYYY_N_tag.rs"))?;
        let day = cap[2].parse()?;
        let tagged = cap.get(3).is_some();
        Ok((Year(year), Day(day), path, tagged))
    }
}

/// Two forms:
///
/// ```ignore
/// xaoc::xaoc! {
///     p1: [r"sample" => 16, "other sample" => 11],
///     p2: ["sample"],  // no expected answer: just print the result
/// }
/// xaoc::xaoc!(sample_idx = 3);  // legacy, see RunOptions setters
/// ```
#[macro_export]
macro_rules! xaoc {
    (@main |$opts:ident| $body:block) => {
        use anyhow::Result;

        fn main() -> Result<()> {
            let mut $opts = $crate::runner::RunOptions::default();
            $body
            let source = $crate::runner::Source {
                pkg: env!("CARGO_PKG_NAME"),
                manifest_dir: env!("CARGO_MANIFEST_DIR"),
                file: file!(),
            };
            $crate::runner::run(source, part1, part2, $opts)
        }
    };
    ( $($i:ident = $e:expr),* $(,)? ) => {
        $crate::xaoc!(@main |opts| { $( opts.$i($e); )* });
    };
    ( $($part:ident : [ $( $input:expr $(=> $ans:expr)? ),* $(,)? ]),* $(,)? ) => {
        $crate::xaoc!(@main |opts| { $(
            opts.$part = Some(vec![ $(
                $crate::runner::Sample::new(
                    $input,
                    None $(.or(Some($crate::runner::IntoExpected::into_expected($ans))))?,
                )
            ),* ]);
        )* });
    };
}

use clap::Parser;

#[derive(Parser, Debug)]
struct Cli {
    #[arg(long)]
    p1: bool,

    #[arg(long)]
    p2: bool,

    /// No-op: samples run by default.
    #[arg(long, hide = true)]
    dev: bool,

    #[arg(long)]
    no_sample: bool,

    /// Print sample inputs.
    #[arg(short, long)]
    verbose: bool,

    /// Use instead of the real input; results aren't recorded for `xaoc submit`.
    #[arg(long)]
    input_file: Option<PathBuf>,
}

/// Lets `=> 3000000000` infer `i128` instead of overflowing the default `i32`.
pub trait IntoExpected {
    fn into_expected(self) -> String;
}

impl IntoExpected for i128 {
    fn into_expected(self) -> String {
        self.to_string()
    }
}

impl IntoExpected for &str {
    fn into_expected(self) -> String {
        self.to_string()
    }
}

#[derive(Clone)]
pub struct Sample {
    pub input: String,
    pub expected: Option<String>,
}

impl Sample {
    /// Drops one leading newline so multi-line raw strings can start on their own line.
    pub fn new(input: &str, expected: Option<String>) -> Self {
        let input = input.strip_prefix('\n').unwrap_or(input);
        Sample {
            input: input.trim_end_matches('\n').to_string(),
            expected,
        }
    }

    fn unchecked(input: String) -> Self {
        Sample {
            input,
            expected: None,
        }
    }

    /// `p1: [...]` entry for the `xaoc!` macro.
    pub fn macro_entry(&self, part: &str) -> String {
        let hashes = (0..)
            .find(|&n| !self.input.contains(&format!("\"{}", "#".repeat(n))))
            .map(|n| "#".repeat(n))
            .unwrap();
        let input = if self.input.contains('\n') {
            format!("r{hashes}\"\n{}\n\"{hashes}", self.input)
        } else {
            format!("r{hashes}\"{}\"{hashes}", self.input)
        };
        let expected = match &self.expected {
            Some(e) if e.parse::<i64>().is_ok() => format!(" => {e}"),
            Some(e) => format!(" => {e:?}"),
            None => String::new(),
        };
        format!("    {part}: [\n        {input}{expected},\n    ],\n")
    }
}

/// Built by `xaoc!`. New form sets `p1`/`p2`; the legacy form calls the setters.
#[derive(Default)]
pub struct RunOptions {
    pub p1: Option<Vec<Sample>>,
    pub p2: Option<Vec<Sample>>,
    legacy: Legacy,
}

#[derive(Default)]
struct Legacy {
    sample_idx: Option<usize>,
    sample_idx2: Option<usize>,
    sample: Option<&'static str>,
    sample2: Option<&'static str>,
    no_sample: bool,
}

impl RunOptions {
    /// Index of the `<code>` element on the puzzle page to use as the sample.
    pub fn sample_idx(&mut self, idx: usize) {
        self.legacy.sample_idx = Some(idx);
    }

    pub fn sample_idx2(&mut self, idx: usize) {
        self.legacy.sample_idx2 = Some(idx);
    }

    pub fn sample(&mut self, sample: &'static str) {
        self.legacy.sample = Some(sample);
    }

    pub fn sample2(&mut self, sample: &'static str) {
        self.legacy.sample2 = Some(sample);
    }

    pub fn no_sample(&mut self, no_sample: bool) {
        self.legacy.no_sample = no_sample;
    }

    /// Runtime guesses never carry expected answers: only expectations written
    /// in the source can gate the real input.
    fn samples(self, puzzle: &Puzzle) -> [Vec<Sample>; 2] {
        let guess = || {
            let guess = puzzle.guess_sample(Part::One).map(|s| s.input);
            guess.map(Sample::unchecked).into_iter().collect::<Vec<_>>()
        };
        if self.p1.is_some() || self.p2.is_some() {
            let p1 = self.p1.unwrap_or_else(guess);
            let p2 = self.p2.unwrap_or_else(|| {
                p1.iter()
                    .map(|s| Sample::unchecked(s.input.clone()))
                    .collect()
            });
            return [p1, p2];
        }
        let l = self.legacy;
        if l.no_sample {
            return [vec![], vec![]];
        }
        let in1 = l
            .sample
            .map(str::to_string)
            .or_else(|| l.sample_idx.and_then(|i| puzzle.code(i)))
            .or_else(|| puzzle.guess_sample(Part::One).map(|s| s.input));
        let in2 = l
            .sample2
            .map(str::to_string)
            .or_else(|| l.sample_idx2.and_then(|i| puzzle.code(i)))
            .or_else(|| in1.clone());
        [
            in1.map(Sample::unchecked).into_iter().collect(),
            in2.map(Sample::unchecked).into_iter().collect(),
        ]
    }
}

pub fn run<F1, D1, F2, D2>(source: Source, part1: F1, part2: F2, opts: RunOptions) -> Result<()>
where
    F1: Fn(&str) -> D1,
    D1: Display,
    F2: Fn(&str) -> D2,
    D2: Display,
{
    let cli = Cli::parse();
    let parts = match (cli.p1, cli.p2) {
        (true, false) => vec![Part::One],
        (false, true) => vec![Part::Two],
        _ => vec![Part::One, Part::Two],
    };
    let solve = |part: Part, input: &str| match part {
        Part::One => part1(input).to_string(),
        Part::Two => part2(input).to_string(),
    };

    let (year, day, source, tagged) = source.resolve()?;
    let token = current_token().context("get token")?;
    let run = Run::new(token.clone(), year, day, Part::One)?;
    let puzzle = run
        .get_puzzle()
        .context("no cached puzzle, run xaoc prepare")?;
    let input = if let Some(path) = &cli.input_file {
        let s = String::from_utf8(std::fs::read(path)?)?;
        s.trim_end_matches('\n').to_string()
    } else {
        run.get_input().context("get input")?
    };
    println!("{}", puzzle.title.green().bold());

    // Replace the previous record before anything that might hang or panic.
    // Tagged runs never feed `xaoc submit`.
    let mut last =
        (cli.input_file.is_none() && !tagged).then(|| LastRun::new(year, day, token.id, source));
    if let Some(last) = &last {
        last.save()?;
    }
    let samples = if cli.no_sample {
        [vec![], vec![]]
    } else {
        opts.samples(&puzzle)
    };
    let mut sample_failed = [false; 2];
    for &part in &parts {
        for (i, sample) in samples[part as usize].iter().enumerate() {
            if cli.verbose {
                println!("{}", format!("sample {part}.{i} input:").red().bold());
                println!("{}", sample.input);
            }
            let res = solve(part, &sample.input);
            let (sym, note) = match &sample.expected {
                None => ("  ", String::new()),
                Some(e) if *e == res => ("✅", String::new()),
                Some(e) => {
                    sample_failed[part as usize] = true;
                    ("❌", format!(" (expected {e})"))
                }
            };
            let sep = if res.contains('\n') { "\n" } else { " " };
            println!("sample {part}.{i} {sym}{sep}{res}{note}");
        }
    }

    for &part in &parts {
        if sample_failed[part as usize] {
            println!("part {part}: sample failed, skipping real input");
            continue;
        }
        let start = Instant::now();
        let res = solve(part, &input);
        let time = start.elapsed().as_millis();
        let res = if res.contains('\n') {
            match crate::puzzle::map_get(&res)? {
                Some(mapped) => mapped,
                None => {
                    std::fs::write("/tmp/xaoc_multiline", res.as_bytes())?;
                    println!(
                        "part {part} ({time}ms), multiline output saved to /tmp/xaoc_multiline\n{res}"
                    );
                    continue;
                }
            }
        } else {
            res
        };
        let run = Run::new(token.clone(), year, day, part)?;
        let sym = match run.check_answer(&res)? {
            AnswerStatus::Good => "✅",
            AnswerStatus::Bad => "❌",
            AnswerStatus::Unknown => "❓",
        };
        println!("part {part} ({time}ms) {sym} [ {res} ]");
        let _ = std::io::stdout().flush();
        if let Some(last) = &mut last {
            last.record(part, res)?;
        }
    }
    Ok(())
}

/// Counts down to the puzzle unlock. Refuses waits over a day: probably the wrong day.
pub fn wait_for_unlock(year: Year, day: Day) -> Result<()> {
    let unlock = unlock_time(year, day) + Duration::from_secs(1);
    let Ok(left) = unlock.duration_since(SystemTime::now()) else {
        return Ok(());
    };
    if left > Duration::from_secs(24 * 3600) {
        bail!("day {day} unlocks in {}h", left.as_secs() / 3600);
    }
    while let Ok(left) = unlock.duration_since(SystemTime::now()) {
        let s = left.as_secs();
        print!(
            "\rday {day} unlocks in {:02}:{:02}:{:02} ",
            s / 3600,
            s / 60 % 60,
            s % 60
        );
        let _ = std::io::stdout().flush();
        std::thread::sleep(left.min(Duration::from_secs(1)));
    }
    println!();
    Ok(())
}

/// `day` defaults to the day after the latest existing solution.
pub fn prepare_day(day: Option<u16>) -> Result<(Year, PathBuf, Day)> {
    let (year, dir) = crate_dir()?;
    let day = match day {
        Some(day) => Day(day),
        None => Day(latest_day(&dir, year)?.map_or(1, |d| d.0 + 1)),
    };
    if !(1..=year.days()).contains(&day.0) {
        bail!("no day {day} in {year}");
    }
    Ok((year, dir, day))
}

pub fn prepare(year: Year, dir: &Path, day: Day) -> Result<()> {
    let run = Run::new(current_token()?, year, day, Part::One)?;
    // The page can lag the unlock by a few seconds.
    let retry_until = unlock_time(year, day) + Duration::from_secs(30);
    let puzzle = loop {
        match run.get_or_fetch_puzzle() {
            Ok(puzzle) => break puzzle,
            Err(e) if SystemTime::now() < retry_until => println!("fetch puzzle: {e:#}, retrying"),
            Err(e) => return Err(e),
        }
        std::thread::sleep(Duration::from_secs(2));
    };
    println!("{}", puzzle.title.green().bold());
    let input = run.get_or_fetch_input()?;
    println!("input {} bytes", input.len());

    let code = dir.join(format!("src/bin/{year}_{day}.rs"));
    if code.exists() {
        println!("Code already exists {code:?}");
        return Ok(());
    }
    let template = include_str!("../fixtures/template.rs");
    let entry = match puzzle.guess_sample(Part::One) {
        Some(sample) => sample.macro_entry("p1"),
        None => "    // p1: [r\"sample\" => answer],\n".to_string(),
    };
    std::fs::write(&code, format!("{template}\nxaoc::xaoc! {{\n{entry}}}\n"))?;
    println!("Created {code:?}\n{entry}");
    Ok(())
}

pub fn sync_answers(force: bool) -> Result<()> {
    let (year, _) = crate_dir()?;
    let token = current_token()?;
    println!("syncing answers for year {year}");
    for day in 1..=year.days() {
        if unlock_time(year, Day(day)) > SystemTime::now() {
            break;
        }
        println!("day {day} ");
        let mut answers = vec![];
        for part in 1..=2 {
            print!("  part {part}: ");
            let run = Run::new(token.clone(), year, Day(day), Part::new(part)?)?;
            if run.get_answer().is_ok() && !force {
                println!("already exists, skipping");
                continue;
            }
            if answers.is_empty() {
                let client = client()?;
                let page = client
                    .get(format!("https://adventofcode.com/{year}/day/{day}"))
                    .header(COOKIE, format!("session={}", token.token))
                    .send()?
                    .error_for_status()?
                    .text()?;
                // Logged-in page: refreshes cached puzzle text with part 2.
                run.store_puzzle(page.clone())?;
                answers = ANSWER_RE
                    .captures_iter(&page)
                    .map(|cap| html_escape::decode_html_entities(&cap[1]).into_owned())
                    .collect::<Vec<_>>();
                if answers.is_empty() {
                    println!("no answers on puzzle page");
                    break;
                }
            }
            let Some(answer) = answers.get(part as usize - 1) else {
                println!("no answer");
                break;
            };
            match run.check_answer(answer)? {
                AnswerStatus::Good => println!("good"),
                AnswerStatus::Bad => bail!("bad {answer}"),
                AnswerStatus::Unknown => {
                    run.set_answer(answer)?;
                    println!("updated");
                }
            }
        }
    }
    Ok(())
}

pub fn run_all(debug: bool) -> Result<()> {
    let (year, dir) = crate_dir()?;
    let mut cmd = Command::new("cargo");
    cmd.current_dir(&dir);
    cmd.arg("build");
    if !debug {
        cmd.arg("--release");
    }
    if !cmd.status()?.success() {
        bail!("build failed");
    }

    let base = dir.join(if debug {
        "target/debug/"
    } else {
        "target/release/"
    });

    let mut present = vec![];
    for entry in std::fs::read_dir(&base)? {
        if let Ok(Some(n)) = (|| {
            let entry = entry?;
            // check if it's an executable file
            if !entry.file_type()?.is_file() || entry.metadata()?.permissions().mode() & 0o111 == 0
            {
                return Ok(None);
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow!("bad file name"))?;
            let Some(caps) = EXE_RE.captures(&name) else {
                return Ok(None);
            };
            if caps.get(1).unwrap().as_str() != year.to_string() {
                return Ok(None);
            }
            anyhow::Ok(Some(caps.get(2).unwrap().as_str().parse::<u16>()?))
        })() {
            present.push(n);
        }
    }

    present.sort();
    for n in present {
        // Old solutions predate default-on samples and may choke on the guessed ones.
        Command::new(base.join(format!("{year}_{n}")))
            .arg("--no-sample")
            .status()?;
    }
    Ok(())
}
