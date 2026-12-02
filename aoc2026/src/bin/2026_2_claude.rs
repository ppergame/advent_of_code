const COLORS: &str = "roygbv";

fn color(c: char) -> usize {
    COLORS.find(c).unwrap()
}

/// Steps forward from color `from` to the next waypoint of color `to` (1..=6).
fn dist(from: usize, to: usize) -> usize {
    (to + 5 - from) % 6 + 1
}

fn part1(inp: &str) -> usize {
    let mut at = color('r');
    let mut total = 0;
    for to in inp.trim().chars().map(color) {
        total += dist(at, to);
        at = to;
    }
    total
}

fn part2(inp: &str) -> usize {
    let mut left = [0usize; 6];
    for c in inp.trim().chars() {
        left[color(c)] += 1;
    }
    let mut at = color('r');
    let mut total = 0;
    for _ in 0..left.iter().sum::<usize>() {
        // Farthest target first: same color (6), then the one just behind (5), ...
        let to = (0..6)
            .map(|back| (at + 6 - back) % 6)
            .find(|&c| left[c] > 0)
            .unwrap();
        left[to] -= 1;
        total += dist(at, to);
        at = to;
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
