use sscanf::sscanf;

fn parse(inp: &str) -> (Vec<char>, usize, usize) {
    let (seed, start, len) = sscanf!(
        inp,
        "Seed: {}\nPassword start: {}\nPassword length: {}",
        &str,
        usize,
        usize
    )
    .unwrap();
    let seed = seed.chars().collect::<Vec<_>>();
    // convert 1-based position to index
    let start = start - 1;
    (seed, start, len)
}

fn roots(pos: usize) -> usize {
    let pos = pos as f64;
    let x = (-1. + (1. + 4. * 2. * pos).sqrt()) / 2.;
    x.trunc() as usize
}

fn part1(inp: &str) -> String {
    let (seed, start, len) = parse(inp);
    solve(&seed, start, len)
}

fn unfold(mut pos: usize, seed_len: usize) -> usize {
    while pos >= seed_len {
        // after step n, there is n*(n+1)/2 + len(seed) characters
        // for character position x:
        // find step n such that x is one of the added chars in step n
        let n = roots(pos - seed_len) + 1;
        // index at which step n ends
        let base = n * (n + 1) / 2 + seed_len - 1;
        // eprintln!("{pos} -> {n} @ {base}");
        // how many from the end
        let offset = base - pos;
        // step n starts at n - 1
        pos = n - 1 + offset;
        // eprintln!("start: {}, offset: {}, mirrored: {}", n, offset, pos);
    }
    pos
}

fn solve(seed: &[char], start: usize, len: usize) -> String {
    let mut ret = String::new();
    for pos in start..start + len {
        ret.push(seed[unfold(pos, seed.len())]);
    }
    ret
}

fn part2(inp: &str) -> String {
    let (seed, start, len) = parse(inp);
    solve(&seed, start + 100000000000000, len)
}

xaoc::xaoc! {
    p1: [
        r"
Seed: abcde
Password start: 60
Password length: 8
" => "dceacbed",
    ],
    p2: [
        r"
Seed: abcde
Password start: 60
Password length: 8
" => "edebcaac",
    ],
}
