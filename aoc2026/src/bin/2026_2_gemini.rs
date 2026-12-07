fn color_idx(b: u8) -> usize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("unknown color: {}", b as char),
    }
}

fn part1(inp: &str) -> usize {
    let mut cur = 0;
    let mut dist = 0;
    for b in inp.bytes() {
        let next = color_idx(b);
        dist += (next + 5 - cur) % 6 + 1;
        cur = next;
    }
    dist
}

fn part2(inp: &str) -> usize {
    let mut counts = [0usize; 6];
    for b in inp.bytes() {
        counts[color_idx(b)] += 1;
    }
    let mut cur = 0;
    let mut dist = 0;
    for _ in 0..inp.len() {
        for d in (1..=6).rev() {
            let next = (cur + d) % 6;
            if counts[next] > 0 {
                counts[next] -= 1;
                dist += d;
                cur = next;
                break;
            }
        }
    }
    dist
}

xaoc::xaoc! {
    p1: [
        "obbvb" => 16,
        "roygbv" => 11,
        "vbgyor" => 30,
        "vvvvvv" => 35,
    ],
    p2: [
        "rybryb" => 32,
        "vrvbvg" => 33,
        "groovyyoyo" => 55,
        "roygbvroygbvroygbv" => 103,
    ],
}
