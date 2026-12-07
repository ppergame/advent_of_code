use hashbrown::HashSet;
use std::collections::VecDeque;

enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(tok: &str) -> Self {
        let s = tok.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
        if s == "oct" {
            Button::Oct
        } else if s == "bksp" {
            Button::Bksp
        } else if let Some(rest) = s.strip_prefix('*') {
            Button::Mul(rest.parse().unwrap())
        } else if let Some(rest) = s.strip_prefix('/') {
            Button::Div(rest.parse().unwrap())
        } else if let Some((a, b)) = s.split_once("->") {
            Button::Replace(a.to_string(), b.to_string())
        } else {
            Button::Append(s.parse().unwrap())
        }
    }

    fn apply(&self, cur: u64) -> u64 {
        match self {
            Button::Append(a) => {
                if cur == 0 {
                    *a
                } else {
                    let mut mult = 10u64;
                    while mult <= *a {
                        mult *= 10;
                    }
                    cur * mult + *a
                }
            }
            Button::Mul(a) => cur * a,
            Button::Div(a) => cur / a,
            Button::Replace(a, b) => cur.to_string().replace(a, b).parse().unwrap(),
            Button::Oct => {
                let mut v = cur;
                let mut res = 0u64;
                let mut place = 1u64;
                while v > 0 {
                    res += (v % 8) * place;
                    v /= 8;
                    place *= 10;
                }
                res
            }
            Button::Bksp => cur / 10,
        }
    }
}

fn parse(inp: &str) -> Vec<Button> {
    inp.split_whitespace().map(Button::parse).collect()
}

fn part1(inp: &str) -> u64 {
    let buttons = parse(inp);
    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut frontier: Vec<u64> = vec![0];
    for _ in 0..3 {
        let mut next = Vec::new();
        for cur in frontier {
            for btn in &buttons {
                let v = btn.apply(cur);
                if seen.insert(v) {
                    next.push(v);
                }
            }
        }
        frontier = next;
    }
    seen.into_iter().sum()
}

fn part2(inp: &str) -> u64 {
    let buttons = parse(inp);
    let mut seen = vec![false; 10_000];
    seen[0] = true;
    let mut q = VecDeque::from([0u64]);
    while let Some(cur) = q.pop_front() {
        for btn in &buttons {
            let v = btn.apply(cur);
            if v < 10_000 && !seen[v as usize] {
                seen[v as usize] = true;
                q.push_back(v);
            }
        }
    }
    seen.iter()
        .enumerate()
        .filter_map(|(i, &ok)| ok.then_some(i as u64))
        .sum()
}

xaoc::xaoc! {
    p1: ["[9] [*9] [/2] [1->9] [oct] [bksp]" => 4268],
    p2: ["[9] [*9] [/2] [1->9] [oct] [bksp]" => 35332647],
}
