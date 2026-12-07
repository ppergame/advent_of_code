use hashbrown::HashMap;

fn parse(inp: &str) -> Vec<(usize, u64)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in inp.lines() {
        let id: u64 = line.parse().unwrap();
        *counts.entry(id).or_default() += 1;
    }
    let mut items: Vec<(usize, u64)> = counts.into_iter().map(|(id, c)| (c, id)).collect();
    items.sort_unstable();
    items
}

fn part1(inp: &str) -> u64 {
    let items = parse(inp);
    items[items.len() - 3..].iter().map(|&(_, id)| id).product()
}

fn part2(inp: &str) -> u64 {
    let items = parse(inp);
    items[..3].iter().map(|&(_, id)| id).product()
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
