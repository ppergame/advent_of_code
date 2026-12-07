use std::collections::{HashMap, VecDeque};

type P = (i64, i64);

fn graph(inp: &str) -> HashMap<u32, Vec<u32>> {
    let mut adj: HashMap<u32, Vec<u32>> = HashMap::new();
    for l in inp.lines() {
        let (a, rest) = l.split_once('-').unwrap();
        let a = a.parse().unwrap();
        for b in rest.split(',').map(|b| b.parse().unwrap()) {
            adj.entry(a).or_default().push(b);
            adj.entry(b).or_default().push(a);
        }
    }
    adj
}

fn bfs(adj: &HashMap<u32, Vec<u32>>, from: u32) -> HashMap<u32, i64> {
    let mut dist = HashMap::from([(from, 0)]);
    let mut q = VecDeque::from([from]);
    while let Some(v) = q.pop_front() {
        for &w in &adj[&v] {
            if !dist.contains_key(&w) {
                dist.insert(w, dist[&v] + 1);
                q.push_back(w);
            }
        }
    }
    dist
}

/// Unfold an n×n grid graph. Graph distance is Manhattan distance, so
/// distances from two adjacent corners A=(0,0) and B=(n-1,0) pin down x and y.
fn unfold(inp: &str) -> (i64, HashMap<u32, P>) {
    let adj = graph(inp);
    let side = (adj.len() as f64).sqrt() as i64 - 1;
    let corners: Vec<u32> = adj.keys().copied().filter(|v| adj[v].len() == 2).collect();
    let a = corners[0];
    let da = bfs(&adj, a);
    let b = *corners.iter().find(|c| da[c] == side).unwrap();
    let db = bfs(&adj, b);
    let pos = adj
        .keys()
        .map(|&v| {
            let (s, t) = (da[&v], db[&v]);
            (v, ((s - t + side) / 2, (s + t - side) / 2))
        })
        .collect();
    (side, pos)
}

fn part1(inp: &str) -> u32 {
    let (side, pos) = unfold(inp);
    let mid = (side / 2, side / 2);
    *pos.iter().find(|(_, p)| **p == mid).unwrap().0
}

/// The eight rotations/reflections of the plane.
const SYMMETRIES: [[i64; 4]; 8] = [
    [1, 0, 0, 1],
    [0, -1, 1, 0],
    [-1, 0, 0, -1],
    [0, 1, -1, 0],
    [-1, 0, 0, 1],
    [1, 0, 0, -1],
    [0, 1, 1, 0],
    [0, -1, -1, 0],
];

/// Where `query` lands once the grid is moved so each anchor sits at its target.
fn place(inp: &str, anchors: [(u32, P); 3], query: u32) -> String {
    let (_, pos) = unfold(inp);
    for [a, b, c, d] in SYMMETRIES {
        let apply = |p: P| (a * p.0 + b * p.1, c * p.0 + d * p.1);
        let (id0, t0) = anchors[0];
        let m0 = apply(pos[&id0]);
        let shift = (t0.0 - m0.0, t0.1 - m0.1);
        let land = |id| {
            let m = apply(pos[&id]);
            (m.0 + shift.0, m.1 + shift.1)
        };
        if anchors.iter().all(|&(id, t)| land(id) == t) {
            let (x, y) = land(query);
            return format!("{x},{y}");
        }
    }
    panic!("no orientation fits the anchors")
}

fn part2(inp: &str) -> String {
    // The puzzle's example is a 3×3 grid with its own anchors and query.
    if inp.lines().count() < 100 {
        place(inp, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7)
    } else {
        place(inp, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
    }
}

xaoc::xaoc! {
    p1: [r"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
" => 6],
    p2: [r"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
" => "12,22"],
}
