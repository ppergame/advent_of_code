use std::convert::identity;

use hashbrown::HashSet;
use num::Integer;
use sscanf::sscanf;

#[derive(Debug, Copy, Clone)]
enum Op {
    Num(i64),
    Mul(i64),
    Div(i64),
    Replace(i64, i64),
    Oct,
    Bksp,
}

fn reradix(mut n: i64, radix: i64, map: impl Fn(i64) -> i64) -> i64 {
    if n == 0 {
        return map(0);
    }
    let mut r = 0;
    let mut f = 1;
    while n != 0 {
        let (quo, rem) = n.div_rem(&radix);
        r += map(rem) * f;
        f *= 10;
        n = quo;
    }
    r
}

impl Op {
    fn parse(s: &str) -> Self {
        if let Some(n) = sscanf!(s, "[{}]", i64) {
            return Op::Num(n);
        }
        if let Some(n) = sscanf!(s, "[*{}]", i64) {
            return Op::Mul(n);
        }
        if let Some(n) = sscanf!(s, "[/{}]", i64) {
            return Op::Div(n);
        }
        if let Some((n1, n2)) = sscanf!(s, "[{}->{}]", i64, i64) {
            return Op::Replace(n1, n2);
        }
        if s == "[oct]" {
            return Op::Oct;
        }
        if s == "[bksp]" {
            return Op::Bksp;
        }
        unreachable!()
    }

    fn apply(self, inp: i64) -> i64 {
        match self {
            Op::Num(n) => inp * 10 + n,
            Op::Mul(n) => inp * n,
            Op::Div(n) => inp / n,
            Op::Replace(n1, n2) => {
                // let s = inp.to_string().replace(n1, &n2.to_string());
                // s.parse().unwrap()
                reradix(inp, 10, |digit| if digit == n1 { n2 } else { digit })
            }
            Op::Oct => reradix(inp, 8, identity),
            Op::Bksp => inp / 10,
        }
    }
}

fn part1(inp: &str) -> i64 {
    let ops = inp.split_whitespace().map(Op::parse).collect::<Vec<_>>();
    let mut res = HashSet::new();
    for op1 in &ops {
        for op2 in &ops {
            for op3 in &ops {
                res.insert(op3.apply(op2.apply(op1.apply(0))));
            }
        }
    }
    res.iter().sum()
}

fn part2(inp: &str) -> i64 {
    let ops = inp.split_whitespace().map(Op::parse).collect::<Vec<_>>();
    let mut seen = HashSet::new();
    let mut todo = vec![0];
    while let Some(n) = todo.pop() {
        for op in &ops {
            let next = op.apply(n);
            if next >= 10000 {
                continue;
            }
            if seen.contains(&next) {
                continue;
            }
            todo.push(next);
            seen.insert(next);
        }
    }
    seen.iter().sum()
}

xaoc::xaoc! {
    p1: [
        r"[9] [*9] [/2] [1->9] [oct] [bksp]" => 4268,
    ],
    p2: [
        r"[9] [*9] [/2] [1->9] [oct] [bksp]" => 35332647,
    ],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_num() {
        assert_eq!(Op::Num(3).apply(0), 3);
    }

    #[test]
    fn test_mul() {
        assert_eq!(Op::Mul(11).apply(0), 0);
        assert_eq!(Op::Mul(11).apply(123), 1353);
    }

    #[test]
    fn test_div() {
        assert_eq!(Op::Div(7).apply(118), 16);
        assert_eq!(Op::Div(7).apply(16), 2);
    }

    #[test]
    fn test_replace() {
        assert_eq!(Op::Replace(1, 8).apply(101), 808);
        assert_eq!(Op::Replace(0, 8).apply(0), 8);
    }

    #[test]
    fn test_oct() {
        assert_eq!(Op::Oct.apply(123), 173);
        assert_eq!(Op::Oct.apply(173), 255);
    }

    #[test]
    fn test_bksp() {
        assert_eq!(Op::Bksp.apply(26), 2);
        assert_eq!(Op::Bksp.apply(2), 0);
    }
}
