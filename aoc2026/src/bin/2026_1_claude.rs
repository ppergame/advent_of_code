use std::collections::HashMap;

/// (count, id) for every distinct id, sorted ascending by count then id.
fn ranked(inp: &str) -> Vec<(usize, i64)> {
    let mut tally = HashMap::new();
    for id in inp.split_whitespace().map(|w| w.parse::<i64>().unwrap()) {
        *tally.entry(id).or_insert(0usize) += 1;
    }
    let mut ranked: Vec<(usize, i64)> = tally.into_iter().map(|(id, n)| (n, id)).collect();
    ranked.sort();
    ranked
}

fn part1(inp: &str) -> i64 {
    ranked(inp).iter().rev().take(3).map(|&(_, id)| id).product()
}

fn part2(inp: &str) -> i64 {
    ranked(inp).iter().take(3).map(|&(_, id)| id).product()
}

xaoc::xaoc! {
    p1: [r"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
" => 186276],
    p2: [r"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
" => 193050],
}
