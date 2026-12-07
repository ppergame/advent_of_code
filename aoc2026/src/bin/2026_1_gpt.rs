use std::collections::HashMap;

fn ranked_ids(inp: &str) -> Vec<u64> {
    let mut counts = HashMap::new();
    for id in inp.lines() {
        *counts.entry(id.parse().unwrap()).or_insert(0usize) += 1;
    }

    let mut ids: Vec<_> = counts.into_iter().collect();
    ids.sort_unstable_by_key(|&(id, count)| (count, id));
    ids.into_iter().map(|(id, _)| id).collect()
}

fn part1(inp: &str) -> u64 {
    ranked_ids(inp).into_iter().rev().take(3).product()
}

fn part2(inp: &str) -> u64 {
    ranked_ids(inp).into_iter().take(3).product()
}

const EXAMPLE: &str = r"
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
";

xaoc::xaoc! {
    p1: [EXAMPLE => 186276],
    p2: [EXAMPLE => 193050],
}
