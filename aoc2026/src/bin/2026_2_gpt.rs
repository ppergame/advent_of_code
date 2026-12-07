const COLORS: &[u8] = b"roygbv";

fn color_index(color: u8) -> usize {
    COLORS.iter().position(|&c| c == color).unwrap()
}

fn distance(from: usize, to: usize) -> usize {
    let n = COLORS.len();
    (to + n - 1 - from) % n + 1
}

fn part1(inp: &str) -> usize {
    let mut current = 0;
    let mut total = 0;
    for next in inp.bytes().map(color_index) {
        total += distance(current, next);
        current = next;
    }
    total
}

fn part2(inp: &str) -> usize {
    let mut counts = [0; COLORS.len()];
    for color in inp.bytes().map(color_index) {
        counts[color] += 1;
    }

    let mut current = 0;
    let mut total = 0;
    // Use every copy of a color before moving backwards around the cycle.
    for next in std::iter::once(0).chain((1..COLORS.len()).rev()) {
        let count = counts[next];
        if count != 0 {
            total += distance(current, next) + COLORS.len() * (count - 1);
            current = next;
        }
    }
    total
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
