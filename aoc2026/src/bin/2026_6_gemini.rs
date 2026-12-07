use hashbrown::{HashMap, HashSet};

fn unfold(inp: &str) -> Vec<Vec<u32>> {
    let mut adj: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in inp.lines() {
        let (lhs, rhs) = line.split_once('-').unwrap();
        let u: u32 = lhs.parse().unwrap();
        for part in rhs.split(',') {
            let v: u32 = part.parse().unwrap();
            adj.entry(u).or_default().push(v);
            adj.entry(v).or_default().push(u);
        }
    }
    for neighbors in adj.values_mut() {
        neighbors.sort_unstable();
        neighbors.dedup();
    }

    let n = (adj.len() as f64).sqrt().round() as usize;
    assert_eq!(n * n, adj.len());

    let corner = *adj.iter().find(|(_, nb)| nb.len() == 2).unwrap().0;
    let mut grid = vec![vec![0u32; n]; n];
    let mut used = HashSet::with_capacity(adj.len());

    grid[0][0] = corner;
    used.insert(corner);
    grid[0][1] = adj[&corner][0];
    used.insert(grid[0][1]);

    for c in 2..n {
        let prev = grid[0][c - 1];
        let next = *adj[&prev]
            .iter()
            .find(|&&nb| !used.contains(&nb) && adj[&nb].len() <= 3)
            .unwrap();
        grid[0][c] = next;
        used.insert(next);
    }

    for r in 1..n {
        for c in 0..n {
            let above = grid[r - 1][c];
            let next = *adj[&above].iter().find(|&&nb| !used.contains(&nb)).unwrap();
            grid[r][c] = next;
            used.insert(next);
        }
    }

    grid
}

fn part1(inp: &str) -> u32 {
    let grid = unfold(inp);
    let mid = grid.len() / 2;
    grid[mid][mid]
}

fn part2(inp: &str) -> String {
    let grid = unfold(inp);
    let mut pos: HashMap<u32, (i64, i64)> = HashMap::with_capacity(grid.len() * grid.len());
    for (r, row) in grid.iter().enumerate() {
        for (c, &id) in row.iter().enumerate() {
            pos.insert(id, (r as i64, c as i64));
        }
    }

    let (anchors, query) = if pos.contains_key(&2026) {
        ([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
    } else {
        ([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7)
    };

    let apply = |swap: bool, sx: i64, sy: i64, (r, c): (i64, i64)| -> (i64, i64) {
        let (a, b) = if swap { (c, r) } else { (r, c) };
        (sx * a, sy * b)
    };

    for swap in [false, true] {
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                let (id0, (tx0, ty0)) = anchors[0];
                let p0 = apply(swap, sx, sy, pos[&id0]);
                let (dx, dy) = (tx0 - p0.0, ty0 - p0.1);
                if anchors.iter().all(|&(id, target)| {
                    let p = apply(swap, sx, sy, pos[&id]);
                    (p.0 + dx, p.1 + dy) == target
                }) {
                    let q = apply(swap, sx, sy, pos[&query]);
                    return format!("{},{}", q.0 + dx, q.1 + dy);
                }
            }
        }
    }
    panic!("no matching orientation");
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
