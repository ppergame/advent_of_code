use hashbrown::HashMap;
use itertools::Itertools;

fn part1(inp: &str) -> i64 {
    let mut m = HashMap::<i64, usize>::new();
    for v in inp.lines().map(|l| l.parse().unwrap()) {
        *m.entry(v).or_default() += 1;
    }
    m.iter()
        .sorted_by_key(|(_, v)| *v)
        .map(|(k, _)| k)
        .rev()
        .take(3)
        .product()
}

fn part2(inp: &str) -> i64 {
    let mut m = HashMap::<i64, usize>::new();
    for v in inp.lines().map(|l| l.parse().unwrap()) {
        *m.entry(v).or_default() += 1;
    }
    m.iter()
        .sorted_by_key(|(_, v)| *v)
        .map(|(k, _)| k)
        .take(3)
        .product()
}

xaoc::xaoc!();
