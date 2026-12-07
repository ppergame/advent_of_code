use std::collections::{HashSet, VecDeque};

enum Button<'a> {
    Append(&'a str),
    Multiply(u64),
    Divide(u64),
    Replace(&'a str, &'a str),
    Octal,
    Backspace,
}

impl<'a> Button<'a> {
    fn parse(label: &'a str) -> Self {
        let label = label.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
        match label {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            _ => match label.as_bytes()[0] {
                b'*' => Self::Multiply(label[1..].parse().unwrap()),
                b'/' => Self::Divide(label[1..].parse().unwrap()),
                _ => match label.split_once("->") {
                    Some((from, to)) => Self::Replace(from, to),
                    None => Self::Append(label),
                },
            },
        }
    }

    fn press(&self, value: u64) -> u64 {
        match self {
            Self::Append(suffix) => format!("{value}{suffix}").parse().unwrap(),
            Self::Multiply(factor) => value * factor,
            Self::Divide(divisor) => value / divisor,
            Self::Replace(from, to) => value.to_string().replace(from, to).parse().unwrap(),
            Self::Octal => format!("{value:o}").parse().unwrap(),
            Self::Backspace => value / 10,
        }
    }
}

fn reachable_sum(inp: &str, press_limit: usize, display_limit: u64) -> u64 {
    let buttons: Vec<_> = inp.split_whitespace().map(Button::parse).collect();
    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([(0, 0)]);

    while let Some((value, presses)) = queue.pop_front() {
        if presses == press_limit {
            break;
        }
        for button in &buttons {
            let next = button.press(value);
            if next <= display_limit && visited.insert(next) {
                queue.push_back((next, presses + 1));
            }
        }
    }
    visited.into_iter().sum()
}

fn part1(inp: &str) -> u64 {
    reachable_sum(inp, 3, u64::MAX)
}

fn part2(inp: &str) -> u64 {
    reachable_sum(inp, usize::MAX, 9_999)
}

xaoc::xaoc! {
    p1: ["[9] [*9] [/2] [1->9] [oct] [bksp]" => 4268],
    p2: ["[9] [*9] [/2] [1->9] [oct] [bksp]" => 35332647],
}
