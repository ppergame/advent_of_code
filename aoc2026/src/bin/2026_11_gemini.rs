#[derive(Clone, Copy)]
enum Op {
    Add(i128),
    SubFrom(i128),
}

impl Op {
    fn apply(self, x: i128) -> i128 {
        match self {
            Op::Add(k) => x + k,
            Op::SubFrom(k) => k - x,
        }
    }
}

#[derive(Clone, Copy)]
enum Cond {
    Always,
    Lt(i128),
    Gt(i128),
}

impl Cond {
    fn holds(self, x: i128) -> bool {
        match self {
            Cond::Always => true,
            Cond::Lt(y) => x < y,
            Cond::Gt(y) => x > y,
        }
    }
}

#[derive(Clone, Copy)]
struct Inst {
    op: Op,
    cond: Cond,
}

fn parse(inp: &str) -> Vec<Inst> {
    inp.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let (op_str, cond) = match line.split_once(" if ") {
                Some((lhs, rhs)) => {
                    let cond = if let Some(v) = rhs.strip_prefix("acc < ") {
                        Cond::Lt(v.parse().unwrap())
                    } else if let Some(v) = rhs.strip_prefix("acc > ") {
                        Cond::Gt(v.parse().unwrap())
                    } else {
                        panic!("bad cond: {rhs}");
                    };
                    (lhs, cond)
                }
                None => (line, Cond::Always),
            };
            let rhs = op_str.strip_prefix("acc = ").unwrap();
            let op = if let Some(v) = rhs.strip_prefix("acc + ") {
                Op::Add(v.parse().unwrap())
            } else if let Some(v) = rhs.strip_suffix(" - acc") {
                Op::SubFrom(v.parse().unwrap())
            } else {
                panic!("bad op: {op_str}");
            };
            Inst { op, cond }
        })
        .collect()
}

/// Piecewise-constant multiplicity function Z -> u128.
/// `vals[0]` holds on (-inf, pts[0]), `vals[i+1]` holds on [pts[i], pts[i+1]).
struct StepFn {
    pts: Vec<i128>,
    vals: Vec<u128>,
}

impl StepFn {
    fn constant(v: u128) -> Self {
        Self {
            pts: Vec::new(),
            vals: vec![v],
        }
    }

    fn normalize(&mut self) {
        let mut pts = Vec::with_capacity(self.pts.len());
        let mut vals = Vec::with_capacity(self.vals.len());
        vals.push(self.vals[0]);
        for (&p, &v) in self.pts.iter().zip(self.vals.iter().skip(1)) {
            if v != *vals.last().unwrap() {
                pts.push(p);
                vals.push(v);
            }
        }
        self.pts = pts;
        self.vals = vals;
    }

    fn eval(&self, x: i128) -> u128 {
        let idx = self.pts.partition_point(|&p| p <= x);
        self.vals[idx]
    }

    fn apply_op(mut self, op: Op) -> Self {
        match op {
            Op::Add(k) => {
                for p in &mut self.pts {
                    *p += k;
                }
            }
            Op::SubFrom(k) => {
                self.pts.reverse();
                for p in &mut self.pts {
                    *p = k - *p + 1;
                }
                self.vals.reverse();
            }
        }
        self
    }

    /// Split into (part on (-inf, c), part on [c, +inf)), zero outside each half.
    fn split(&self, c: i128) -> (Self, Self) {
        let idx = self.pts.partition_point(|&p| p < c);

        let mut lo_pts = self.pts[..idx].to_vec();
        lo_pts.push(c);
        let mut lo_vals = self.vals[..=idx].to_vec();
        lo_vals.push(0);
        let mut lo = Self {
            pts: lo_pts,
            vals: lo_vals,
        };
        lo.normalize();

        let (hi_pts, hi_vals) = if idx < self.pts.len() && self.pts[idx] == c {
            let mut v = Vec::with_capacity(self.vals.len() - idx);
            v.push(0);
            v.extend_from_slice(&self.vals[idx + 1..]);
            (self.pts[idx..].to_vec(), v)
        } else {
            let mut p = Vec::with_capacity(self.pts.len() - idx + 1);
            p.push(c);
            p.extend_from_slice(&self.pts[idx..]);
            let mut v = Vec::with_capacity(self.vals.len() - idx + 1);
            v.push(0);
            v.extend_from_slice(&self.vals[idx..]);
            (p, v)
        };
        let mut hi = Self {
            pts: hi_pts,
            vals: hi_vals,
        };
        hi.normalize();

        (lo, hi)
    }

    fn add(&self, other: &Self) -> Self {
        let (mut i, mut j) = (0, 0);
        let (mut va, mut vb) = (self.vals[0], other.vals[0]);
        let mut pts = Vec::with_capacity(self.pts.len() + other.pts.len());
        let mut vals = Vec::with_capacity(self.vals.len() + other.vals.len());
        vals.push(va + vb);
        while i < self.pts.len() || j < other.pts.len() {
            let p = match (self.pts.get(i), other.pts.get(j)) {
                (Some(&a), Some(&b)) => a.min(b),
                (Some(&a), None) => a,
                (None, Some(&b)) => b,
                (None, None) => unreachable!(),
            };
            if i < self.pts.len() && self.pts[i] == p {
                i += 1;
                va = self.vals[i];
            }
            if j < other.pts.len() && other.pts[j] == p {
                j += 1;
                vb = other.vals[j];
            }
            let sum = va + vb;
            if sum != *vals.last().unwrap() {
                pts.push(p);
                vals.push(sum);
            }
        }
        Self { pts, vals }
    }
}

fn part1(inp: &str) -> i128 {
    let insts = parse(inp);
    let mut acc = 2026i128;
    for inst in insts {
        if inst.cond.holds(acc) {
            acc = inst.op.apply(acc);
        }
    }
    acc
}

fn part2(inp: &str) -> u128 {
    let insts = parse(inp);
    let mut dist = StepFn::constant(1);
    for inst in insts {
        dist = match inst.cond {
            Cond::Always => dist.apply_op(inst.op),
            Cond::Lt(y) => {
                let (lo, hi) = dist.split(y);
                lo.apply_op(inst.op).add(&hi)
            }
            Cond::Gt(y) => {
                let (lo, hi) = dist.split(y + 1);
                lo.add(&hi.apply_op(inst.op))
            }
        };
    }
    dist.eval(2026)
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
