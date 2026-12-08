struct Spec<'a> {
    seed: &'a [u8],
    start: u64,
    len: u64,
}

fn parse(inp: &str) -> Spec<'_> {
    let mut lines = inp.lines();
    let seed = lines
        .next()
        .unwrap()
        .strip_prefix("Seed: ")
        .unwrap()
        .as_bytes();
    let start = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();
    let len = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();
    Spec { seed, start, len }
}

fn char_at(seed: &[u8], mut idx: u64) -> char {
    let base = seed.len() as u64;
    while idx >= base {
        let k = idx - base;
        // Step n (1-based) appends n bytes at [base + T_{n-1}, base + T_n)
        // by reversing the slice [n - 1 .. 2n - 1].
        let n = ((8 * k + 1).isqrt() + 1) / 2;
        let offset = k - n * (n - 1) / 2;
        idx = (2 * n - 2) - offset;
    }
    seed[idx as usize] as char
}

fn password(spec: &Spec<'_>, start_offset: u64) -> String {
    let start = spec.start - 1 + start_offset;
    (start..start + spec.len)
        .map(|i| char_at(spec.seed, i))
        .collect()
}

fn part1(inp: &str) -> String {
    password(&parse(inp), 0)
}

fn part2(inp: &str) -> String {
    password(&parse(inp), 100_000_000_000_000)
}

xaoc::xaoc! {
    p1: [r"
Seed: abcde
Password start: 60
Password length: 8
" => "dceacbed"],
    p2: [r"
Seed: abcde
Password start: 60
Password length: 8
" => "edebcaac"],
}
