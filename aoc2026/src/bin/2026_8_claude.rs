struct Params {
    seed: Vec<u8>,
    start: u64,
    len: u64,
}

fn parse(inp: &str) -> Params {
    let mut fields = inp.lines().map(|l| l.split_once(": ").unwrap().1.trim());
    let seed = fields.next().unwrap().as_bytes().to_vec();
    let start = fields.next().unwrap().parse().unwrap();
    let len = fields.next().unwrap().parse().unwrap();
    Params { seed, start, len }
}

/// Letter at 1-based position `p`, traced back to the seed.
///
/// After step N the string has `s + N(N+1)/2` letters. Step N appends the
/// letters at positions N..=2N-1 reversed, so its k-th appended letter
/// (k = 1..=N) is a copy of position 2N-k.
fn letter_at(seed: &[u8], mut p: u64) -> u8 {
    let s = seed.len() as u64;
    let len_after = |n: u64| s + n * (n + 1) / 2;
    while p > s {
        let mut n = (2 * (p - s)).isqrt();
        while len_after(n) < p {
            n += 1;
        }
        while n > 1 && len_after(n - 1) >= p {
            n -= 1;
        }
        let k = p - len_after(n - 1);
        p = 2 * n - k;
    }
    seed[(p - 1) as usize]
}

fn password(Params { seed, start, len }: &Params) -> String {
    (*start..start + len)
        .map(|p| letter_at(seed, p) as char)
        .collect()
}

fn part1(inp: &str) -> String {
    password(&parse(inp))
}

fn part2(inp: &str) -> String {
    let mut params = parse(inp);
    params.start += 100_000_000_000_000;
    password(&params)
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
