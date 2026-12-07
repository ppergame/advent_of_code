use std::collections::HashSet;

enum Button {
    Append(String),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(s: &str) -> Button {
        let s = s.trim_matches(['[', ']']);
        if let Some(a) = s.strip_prefix('*') {
            Button::Mul(a.parse().unwrap())
        } else if let Some(a) = s.strip_prefix('/') {
            Button::Div(a.parse().unwrap())
        } else if let Some((a, b)) = s.split_once("->") {
            Button::Replace(a.into(), b.into())
        } else if s == "oct" {
            Button::Oct
        } else if s == "bksp" {
            Button::Bksp
        } else {
            Button::Append(s.into())
        }
    }

    fn press(&self, v: u64) -> u64 {
        let num = |s: String| s.parse().unwrap();
        match self {
            Button::Append(a) if v == 0 => num(a.clone()),
            Button::Append(a) => num(format!("{v}{a}")),
            Button::Mul(a) => v * a,
            Button::Div(a) => v / a,
            Button::Replace(a, b) => num(v.to_string().replace(a, b)),
            Button::Oct => num(format!("{v:o}")),
            Button::Bksp => v / 10,
        }
    }
}

/// Breadth-first: every value reachable within `presses` presses, with
/// results above `cap` treated as no-ops.
fn reachable(inp: &str, presses: usize, cap: u64) -> u64 {
    let buttons: Vec<Button> = inp.split_whitespace().map(Button::parse).collect();
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..presses {
        if frontier.is_empty() {
            break;
        }
        let mut next = vec![];
        for &v in &frontier {
            for b in &buttons {
                let w = b.press(v);
                if w <= cap && seen.insert(w) {
                    next.push(w);
                }
            }
        }
        frontier = next;
    }
    seen.iter().sum()
}

fn part1(inp: &str) -> u64 {
    reachable(inp, 3, u64::MAX)
}

fn part2(inp: &str) -> u64 {
    reachable(inp, usize::MAX, 9999)
}

xaoc::xaoc! {
    p1: ["[9] [*9] [/2] [1->9] [oct] [bksp]" => 4268],
    p2: ["[9] [*9] [/2] [1->9] [oct] [bksp]" => 35332647],
}
