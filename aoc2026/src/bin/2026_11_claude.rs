enum Op {
    Add(i128),
    Sub(i128), // acc = X - acc
}

enum Cond {
    Always,
    Lt(i128),
    Gt(i128),
}

fn parse(inp: &str) -> Vec<(Op, Cond)> {
    inp.lines()
        .map(|line| {
            let (instr, cond) = match line.split_once(" if acc ") {
                Some((instr, cond)) => {
                    let y = cond[2..].parse().unwrap();
                    let cond = if cond.starts_with('<') { Cond::Lt(y) } else { Cond::Gt(y) };
                    (instr, cond)
                }
                None => (line, Cond::Always),
            };
            let rhs = instr.strip_prefix("acc = ").unwrap();
            let op = match rhs.strip_prefix("acc + ") {
                Some(x) => Op::Add(x.parse().unwrap()),
                None => Op::Sub(rhs.strip_suffix(" - acc").unwrap().parse().unwrap()),
            };
            (op, cond)
        })
        .collect()
}

fn part1(inp: &str) -> i128 {
    let mut acc: i128 = 2026;
    for (op, cond) in parse(inp) {
        let run = match cond {
            Cond::Always => true,
            Cond::Lt(y) => acc < y,
            Cond::Gt(y) => acc > y,
        };
        if run {
            acc = match op {
                Op::Add(x) => acc + x,
                Op::Sub(x) => x - acc,
            };
        }
    }
    acc
}

/// `count` inputs currently map to each accumulator value in `lo..=hi`.
#[derive(Clone, Copy)]
struct Seg {
    lo: i128,
    hi: i128,
    count: u64,
}

impl Seg {
    fn apply(self, op: &Op) -> Seg {
        match *op {
            Op::Add(x) => Seg { lo: self.lo + x, hi: self.hi + x, ..self },
            Op::Sub(x) => Seg { lo: x - self.hi, hi: x - self.lo, ..self },
        }
    }

    fn nonempty(self) -> Option<Seg> {
        (self.lo <= self.hi).then_some(self)
    }
}

/// Sums overlapping segments into disjoint ones, merging neighbours with equal counts, so the
/// segment count grows by O(1) per instruction instead of doubling per condition.
fn normalize(segs: Vec<Seg>) -> Vec<Seg> {
    let mut events: Vec<(i128, i64)> = segs
        .iter()
        .flat_map(|s| [(s.lo, s.count as i64), (s.hi + 1, -(s.count as i64))])
        .collect();
    events.sort();
    let mut out: Vec<Seg> = vec![];
    let mut count = 0;
    for (i, &(at, delta)) in events.iter().enumerate() {
        count += delta;
        let Some(&(next, _)) = events.get(i + 1) else { break };
        if count == 0 || next == at {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.hi + 1 == at && last.count == count as u64 => last.hi = next - 1,
            _ => out.push(Seg { lo: at, hi: next - 1, count: count as u64 }),
        }
    }
    out
}

fn part2(inp: &str) -> u64 {
    // Far beyond anything the input's constants can drag a finite value to.
    const INF: i128 = 1 << 100;
    let mut segs = vec![Seg { lo: -INF, hi: INF, count: 1 }];
    for (op, cond) in parse(inp) {
        let next = segs
            .into_iter()
            .flat_map(|s| {
                let (run, skip) = match cond {
                    Cond::Always => (Some(s), None),
                    Cond::Lt(y) => (
                        Seg { hi: s.hi.min(y - 1), ..s }.nonempty(),
                        Seg { lo: s.lo.max(y), ..s }.nonempty(),
                    ),
                    Cond::Gt(y) => (
                        Seg { lo: s.lo.max(y + 1), ..s }.nonempty(),
                        Seg { hi: s.hi.min(y), ..s }.nonempty(),
                    ),
                };
                [run.map(|s| s.apply(&op)), skip]
            })
            .flatten()
            .collect();
        segs = normalize(next);
    }
    segs.iter().filter(|s| (s.lo..=s.hi).contains(&2026)).map(|s| s.count).sum()
}

xaoc::xaoc! {
    p1: [r"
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
" => 3545],
    p2: [r"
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
" => 40],
}
