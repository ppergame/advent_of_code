use num::BigRational as Q;
use num::{One, Zero};
use std::collections::{BTreeMap, HashMap};

/// A linear equation over location variables, shared by both axes:
/// sum(coef[v] * pos[v]) = rhs, solved for x and y at once.
#[derive(Clone)]
struct Row {
    coef: BTreeMap<usize, Q>,
    rhs: [Q; 2],
}

impl Row {
    /// self -= f * other
    fn sub(&mut self, f: &Q, other: &Row) {
        for (&v, c) in &other.coef {
            let e = self.coef.entry(v).or_insert_with(Q::zero);
            *e -= f * c;
            if e.is_zero() {
                self.coef.remove(&v);
            }
        }
        for k in 0..2 {
            self.rhs[k] -= f * &other.rhs[k];
        }
    }
}

fn q(n: i64) -> Q {
    Q::from_integer(n.into())
}

fn pair(s: &str) -> [Q; 2] {
    let (x, y) = s.split_once(',').unwrap();
    [q(x.parse().unwrap()), q(y.parse().unwrap())]
}

fn parse(inp: &str) -> (HashMap<&str, usize>, Vec<Row>) {
    let mut ids = HashMap::new();
    let mut rows = vec![];
    for l in inp.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        let mut id = |n| {
            let next = ids.len();
            *ids.entry(n).or_insert(next)
        };
        let (terms, rhs) = match w[2] {
            // a = p
            "at" => (vec![(id(w[0]), 1)], pair(w[3])),
            // 2z - x - y = 0
            "between" => (
                vec![(id(w[0]), 2), (id(w[3]), -1), (id(w[5]), -1)],
                [q(0), q(0)],
            ),
            // a - b = d
            _ => (vec![(id(w[0]), 1), (id(w[4]), -1)], pair(w[2])),
        };
        let coef = terms.into_iter().map(|(v, c)| (v, q(c))).collect();
        rows.push(Row { coef, rhs });
    }
    (ids, rows)
}

/// Gauss-Jordan elimination. Returns positions of every location the
/// instructions pin down uniquely; the rest stay free.
fn solve(rows: Vec<Row>) -> HashMap<usize, [Q; 2]> {
    let mut pivots: BTreeMap<usize, Row> = BTreeMap::new();
    for mut r in rows {
        for (p, pr) in &pivots {
            if let Some(f) = r.coef.get(p).cloned() {
                r.sub(&f, pr);
            }
        }
        let Some((&p, lead)) = r.coef.first_key_value() else {
            assert!(r.rhs.iter().all(Q::is_zero), "contradictory instructions");
            continue;
        };
        let inv = Q::one() / lead;
        r.coef.values_mut().for_each(|c| *c *= &inv);
        r.rhs.iter_mut().for_each(|c| *c *= &inv);
        for pr in pivots.values_mut() {
            if let Some(f) = pr.coef.get(&p).cloned() {
                pr.sub(&f, &r);
            }
        }
        pivots.insert(p, r);
    }
    pivots
        .into_iter()
        .filter(|(_, r)| r.coef.len() == 1)
        .map(|(p, r)| (p, r.rhs))
        .collect()
}

fn find(inp: &str, name: &str) -> String {
    let (ids, rows) = parse(inp);
    let [x, y] = &solve(rows)[&ids[name]];
    format!("{x},{y}")
}

fn part1(inp: &str) -> String {
    find(inp, "SHOVEL")
}

fn part2(inp: &str) -> String {
    find(inp, "X")
}

xaoc::xaoc! {
    p1: [r"
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
" => "10185,13797"],
    p2: [],
}
