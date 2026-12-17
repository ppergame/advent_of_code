use itertools::Itertools;
use std::collections::BTreeMap;

const PI: i64 = 2026;

enum Guard {
    Always,
    Below(i64),
    AtLeast(i64),
}

struct Instruction {
    sign: i64,
    offset: i64,
    guard: Guard,
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        match self.guard {
            Guard::Below(x) if acc >= x => acc,
            Guard::AtLeast(x) if acc < x => acc,
            _ => self.sign * acc + self.offset,
        }
    }
}

fn parse(inp: &str) -> impl Iterator<Item = Instruction> {
    inp.lines().map(|line| {
        let words = line.split_whitespace().collect_vec();
        let (sign, offset) = match words[..5] {
            ["acc", "=", "acc", "+", x] => (1, x),
            ["acc", "=", x, "-", "acc"] => (-1, x),
            _ => unreachable!(),
        };
        let guard = match words[5..] {
            ["if", "acc", "<", y] => Guard::Below(y.parse().unwrap()),
            ["if", "acc", ">", y] => Guard::AtLeast(y.parse::<i64>().unwrap() + 1),
            [] => Guard::Always,
            _ => unreachable!(),
        };
        Instruction {
            sign,
            offset: offset.parse().unwrap(),
            guard,
        }
    })
}

fn part1(inp: &str) -> i64 {
    parse(inp).fold(PI, |acc, inst| inst.apply(acc))
}

fn part2(inp: &str) -> i64 {
    // Each instruction can reduce |acc| by at most |offset|.
    let radius = PI + parse(inp).map(|i| i.offset.abs()).sum::<i64>();
    let mut jumps = BTreeMap::from([(-radius, 1), (radius + 1, -1)]);

    for inst in parse(inp) {
        // Split at the guard so each run maps bijectively to another interval.
        if let Guard::Below(x) | Guard::AtLeast(x) = inst.guard {
            jumps.entry(x).or_default();
        }

        // Store changes in multiplicity so overlapping images add up.
        let mut next = BTreeMap::new();
        let mut count = 0;
        for ((lo, delta), (end, _)) in jumps.into_iter().tuple_windows() {
            count += delta;
            if count == 0 {
                continue;
            }
            let (a, b) = (inst.apply(lo), inst.apply(end - 1));
            *next.entry(a.min(b)).or_default() += count;
            *next.entry(a.max(b) + 1).or_default() -= count;
        }
        jumps = next;
    }
    jumps.range(..=PI).map(|(_, delta)| delta).sum()
}

const SAMPLE: &str = r"
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

xaoc::xaoc! {
    p1: [SAMPLE => 3545],
    p2: [SAMPLE => 40],
}
