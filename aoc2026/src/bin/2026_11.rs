use rangemap::RangeSet;
use sscanf::sscanf;

enum Insn {
    Add(i64, Option<Check>),
    Sub(i64, Option<Check>),
}

impl Insn {
    fn parse(inp: &str) -> Vec<Insn> {
        inp.lines()
            .map(|l| {
                let mut sp = l.split(" if ");
                let exp = sp.next().unwrap();
                let cond = sp.next().map(|s| {
                    let (op, n) = sscanf!(s, "acc {} {}", char, i64).unwrap();
                    if op == '<' {
                        Check::Lt(n)
                    } else if op == '>' {
                        Check::Gt(n)
                    } else {
                        unreachable!()
                    }
                });
                if let Some(n) = sscanf!(exp, "acc = acc + {}", i64) {
                    Insn::Add(n, cond)
                } else if let Some(n) = sscanf!(exp, "acc = {} - acc", i64) {
                    Insn::Sub(n, cond)
                } else {
                    unreachable!();
                }
            })
            .collect()
    }

    fn apply(&self, acc: i64) -> i64 {
        let (ret, check) = match self {
            Insn::Add(n, ck) => (acc + n, ck),
            Insn::Sub(n, ck) => (n - acc, ck),
        };
        if check.as_ref().is_none_or(|ck| ck.check(acc)) {
            ret
        } else {
            acc
        }
    }
}

enum Check {
    Lt(i64),
    Gt(i64),
}

impl Check {
    fn check(&self, acc: i64) -> bool {
        match self {
            Check::Lt(n) => acc < *n,
            Check::Gt(n) => acc > *n,
        }
    }
}

fn part1(inp: &str) -> i64 {
    let mut acc = 2026;
    for insn in Insn::parse(inp) {
        acc = insn.apply(acc);
    }
    acc
}

fn check_merge(check: Check, mut pre: RangeSet<i64>, mut rr: RangeSet<i64>) -> RangeSet<i64> {
    match check {
        Check::Lt(n) => {
            pre.remove(n..i64::MAX);
            rr.remove(i64::MIN..n);
            pre.union(&rr).collect()
        }
        Check::Gt(n) => {
            pre.remove(i64::MIN..n + 1);
            rr.remove(n + 1..i64::MAX);
            pre.union(&rr).collect()
        }
    }
}

fn part2(inp: &str) -> i64 {
    let prog = Insn::parse(inp);
    let mut rr = RangeSet::new();
    rr.insert(2026..2027);
    for insn in prog.into_iter().rev() {
        rr = match insn {
            Insn::Add(n, check) => {
                let pre = rr.iter().map(|r| r.start - n..r.end - n).collect();
                if let Some(check) = check {
                    check_merge(check, pre, rr)
                } else {
                    pre
                }
            }
            Insn::Sub(n, check) => {
                let pre = rr.iter().map(|r| n - r.end + 1..n - r.start + 1).collect();
                if let Some(check) = check {
                    check_merge(check, pre, rr)
                } else {
                    pre
                }
            }
        };
    }
    rr.iter().map(|r| r.end - r.start).sum::<i64>()
}

xaoc::xaoc! {
    p1: [
        r"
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
" => 3545,
    ],
    p2: [
        r"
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
" => 40,
    ],
}
