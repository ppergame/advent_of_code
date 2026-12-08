fn letter_at(seed: &[u8], mut index: u64) -> char {
    let seed_len = seed.len() as u64;
    while index >= seed_len {
        let appended = index - seed_len;
        // Step n starts after n*(n-1)/2 appended letters. Invert that bound.
        let step = ((8 * appended + 1).isqrt() + 1) / 2;
        let block_start = step * (step - 1) / 2;
        // The reversed block starts with the last letter of the source slice.
        index = 2 * step - 2 - (appended - block_start);
    }
    char::from(seed[index as usize])
}

fn password(inp: &str, start_offset: u64) -> String {
    let mut lines = inp.lines();
    let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
    let start: u64 = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();
    let length: u64 = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();
    let first = start - 1 + start_offset;

    (first..first + length)
        .map(|index| letter_at(seed.as_bytes(), index))
        .collect()
}

fn part1(inp: &str) -> String {
    password(inp, 0)
}

fn part2(inp: &str) -> String {
    password(inp, 100_000_000_000_000)
}

const SAMPLE: &str = r"
Seed: abcde
Password start: 60
Password length: 8
";

xaoc::xaoc! {
    p1: [SAMPLE => "dceacbed"],
    p2: [SAMPLE => "edebcaac"],
}
