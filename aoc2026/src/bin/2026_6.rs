use hashbrown::HashMap;
use num::integer::Roots;
use sscanf::sscanf;
use std::collections::{BTreeMap, BTreeSet};

type Fill = HashMap<(i64, i64), i64>;
type RFill = HashMap<i64, (i64, i64)>;

fn parse(inp: &str) -> Fill {
    let mut adj = BTreeMap::<i64, BTreeSet<i64>>::new();
    for l in inp.lines() {
        let (o, ee) = sscanf!(l, "{}-{}", i64, &str).unwrap();
        for e in ee.split(',') {
            let e = e.parse::<i64>().unwrap();
            adj.entry(o).or_default().insert(e);
            adj.entry(e).or_default().insert(o);
        }
    }
    let mut fill = Fill::new();
    let len = adj.len().sqrt() as i64;
    let mut prev = *adj.iter().find(|(_, ee)| ee.len() == 2).unwrap().0;
    fill.insert((0, 0), prev);
    let mut cur = prev;
    let mut col = 1;
    loop {
        let next = adj[&cur]
            .iter()
            .copied()
            .find(|e| *e != prev && adj[e].len() < 4)
            .unwrap();
        prev = cur;
        cur = next;
        fill.insert((0, col), cur);
        col += 1;
        if adj[&cur].len() == 2 {
            break;
        }
    }
    for r in 1..len {
        for c in 0..len {
            for num in &adj[&fill[&(r - 1, c)]] {
                if Some(num) == fill.get(&(r - 1, c - 1))
                    || Some(num) == fill.get(&(r - 1, c + 1))
                    || Some(num) == fill.get(&(r - 2, c))
                {
                    continue;
                }
                fill.insert((r, c), *num);
                break;
            }
        }
    }
    fill
}

fn part1(inp: &str) -> i64 {
    let rot = Rotator::new(inp);
    rot.part1
}

struct Rotator {
    fill: RFill,
    len: i64,
    part1: i64,
    one: (i64, i64),
    two: (i64, i64),
    three: (i64, i64),
    target: i64,
}

impl Rotator {
    fn new(inp: &str) -> Self {
        let fill = parse(inp);
        let len = fill.len().sqrt() as i64;
        let part1 = fill[&(len / 2, len / 2)];
        let dev = fill.len() < 10;
        let one = if dev { (11, 20) } else { (47, 30) };
        let two = if dev { (10, 22) } else { (29, 59) };
        let three = if dev { (12, 20) } else { (56, 35) };
        let target = if dev { 7 } else { 2026 };
        let mut fill = fill.into_iter().map(|(k, v)| (v, k)).collect::<RFill>();
        let (one_r, one_c) = fill[&1];
        for (r, c) in fill.values_mut() {
            *r = *r + one.0 - one_r;
            *c = *c + one.1 - one_c;
        }

        Self {
            fill,
            part1,
            len,
            one,
            two,
            three,
            target,
        }
    }

    #[allow(dead_code)]
    fn print(&self) {
        let mut min_r = i64::MAX;
        let mut min_c = i64::MAX;
        let fill = self
            .fill
            .iter()
            .map(|(k, v)| {
                min_r = min_r.min(v.0);
                min_c = min_c.min(v.1);
                (*v, *k)
            })
            .collect::<Fill>();
        for r in 0..self.len {
            for c in 0..self.len {
                eprint!("{:>5}", fill[&(r + min_r, c + min_c)]);
            }
            eprintln!();
        }
    }

    fn flip(&mut self) {
        for (_, c) in self.fill.values_mut() {
            *c = self.one.1 - (*c - self.one.1);
        }
    }

    fn rotate(&mut self) {
        for (r, c) in self.fill.values_mut() {
            let nr = self.one.0 - (*c - self.one.1);
            let nc = self.one.1 + (*r - self.one.0);
            *r = nr;
            *c = nc;
        }
    }

    fn check(&self) -> bool {
        assert_eq!(self.fill[&1], self.one);
        self.fill[&2] == self.two && self.fill[&3] == self.three
    }

    fn res(&mut self) -> String {
        for i in 0..2 {
            if i == 1 {
                self.flip();
            }
            for _ in 0..4 {
                // self.print();
                if self.check() {
                    let (r, c) = self.fill[&self.target];
                    return format!("{r},{c}");
                }
                self.rotate();
            }
        }
        unreachable!();
    }
}

fn part2(inp: &str) -> String {
    let mut rot = Rotator::new(inp);
    rot.res()
}

xaoc::xaoc! {
    p1: [
        r"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
" => 6,
    ],
    p2: [
        r"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
" => "12,22",
    ],
}
