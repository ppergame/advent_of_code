use hashbrown::HashMap;
use std::collections::VecDeque;

enum Eq<'a> {
    At(&'a str, f64, f64),
    From(&'a str, &'a str, f64, f64),
    Between(&'a str, &'a str, &'a str),
}

fn parse_coords(s: &str) -> (f64, f64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse(inp: &str) -> Vec<Eq<'_>> {
    inp.lines()
        .map(|line| {
            let (lhs, rhs) = line.split_once(" is ").unwrap();
            if let Some(rest) = rhs.strip_prefix("at ") {
                let (x, y) = parse_coords(rest);
                Eq::At(lhs, x, y)
            } else if let Some(rest) = rhs.strip_prefix("between ") {
                let (a, b) = rest.split_once(" and ").unwrap();
                Eq::Between(lhs, a, b)
            } else {
                let (off, src) = rhs.split_once(" from ").unwrap();
                let (dx, dy) = parse_coords(off);
                Eq::From(lhs, src, dx, dy)
            }
        })
        .collect()
}

fn solve_for<'a>(inp: &'a str, target: &'a str) -> Option<String> {
    let eqs = parse(inp);
    let mut adj: HashMap<&str, Vec<usize>> = HashMap::new();
    for (idx, eq) in eqs.iter().enumerate() {
        match *eq {
            Eq::At(a, _, _) => adj.entry(a).or_default().push(idx),
            Eq::From(a, b, _, _) => {
                adj.entry(a).or_default().push(idx);
                adj.entry(b).or_default().push(idx);
            }
            Eq::Between(a, b, c) => {
                adj.entry(a).or_default().push(idx);
                adj.entry(b).or_default().push(idx);
                adj.entry(c).or_default().push(idx);
            }
        }
    }
    if !adj.contains_key(target) {
        return None;
    }

    // BFS to extract the connected component containing `target`.
    let mut var_id: HashMap<&str, usize> = HashMap::new();
    let mut comp_eqs = Vec::new();
    let mut seen_eq = vec![false; eqs.len()];
    let mut q = VecDeque::new();

    var_id.insert(target, 0);
    q.push_back(target);

    let push_var = |name: &'a str, var_id: &mut HashMap<&'a str, usize>, q: &mut VecDeque<&'a str>| {
        let next = var_id.len();
        if let hashbrown::hash_map::Entry::Vacant(e) = var_id.entry(name) {
            e.insert(next);
            q.push_back(name);
        }
    };

    while let Some(u) = q.pop_front() {
        for &ei in &adj[u] {
            if seen_eq[ei] {
                continue;
            }
            seen_eq[ei] = true;
            comp_eqs.push(ei);
            match eqs[ei] {
                Eq::At(a, _, _) => push_var(a, &mut var_id, &mut q),
                Eq::From(a, b, _, _) => {
                    push_var(a, &mut var_id, &mut q);
                    push_var(b, &mut var_id, &mut q);
                }
                Eq::Between(a, b, c) => {
                    push_var(a, &mut var_id, &mut q);
                    push_var(b, &mut var_id, &mut q);
                    push_var(c, &mut var_id, &mut q);
                }
            }
        }
    }

    let n = var_id.len();
    let m = comp_eqs.len();
    let cols = n + 2;
    let mut mat = vec![vec![0.0f64; cols]; m];

    for (r, &ei) in comp_eqs.iter().enumerate() {
        match eqs[ei] {
            Eq::At(a, x, y) => {
                mat[r][var_id[a]] += 1.0;
                mat[r][n] += x;
                mat[r][n + 1] += y;
            }
            Eq::From(a, b, dx, dy) => {
                mat[r][var_id[a]] += 1.0;
                mat[r][var_id[b]] -= 1.0;
                mat[r][n] += dx;
                mat[r][n + 1] += dy;
            }
            Eq::Between(a, b, c) => {
                mat[r][var_id[a]] += 2.0;
                mat[r][var_id[b]] -= 1.0;
                mat[r][var_id[c]] -= 1.0;
            }
        }
    }

    // Reduced row echelon form with partial pivoting.
    let mut pivot_row = 0;
    let mut row_of_col = vec![None; n];
    for col in 0..n {
        if pivot_row >= m {
            break;
        }
        let mut best = pivot_row;
        let mut best_val = mat[pivot_row][col].abs();
        for r in (pivot_row + 1)..m {
            let v = mat[r][col].abs();
            if v > best_val {
                best_val = v;
                best = r;
            }
        }
        if best_val < 1e-9 {
            continue;
        }
        mat.swap(pivot_row, best);
        let diag = mat[pivot_row][col];
        for c in col..cols {
            mat[pivot_row][c] /= diag;
        }
        for r in 0..m {
            if r == pivot_row {
                continue;
            }
            let factor = mat[r][col];
            if factor.abs() < 1e-12 {
                continue;
            }
            mat[r][col] = 0.0;
            for c in (col + 1)..cols {
                mat[r][c] -= factor * mat[pivot_row][c];
            }
        }
        row_of_col[col] = Some(pivot_row);
        pivot_row += 1;
    }

    let r = row_of_col[0].expect("target variable is not uniquely determined");
    for c in 1..n {
        assert!(
            mat[r][c].abs() < 1e-6,
            "target variable depends on free variable {c}: {}",
            mat[r][c]
        );
    }
    let x = mat[r][n].round() as i64;
    let y = mat[r][n + 1].round() as i64;
    assert!((mat[r][n] - x as f64).abs() < 1e-5, "non-integer x: {}", mat[r][n]);
    assert!((mat[r][n + 1] - y as f64).abs() < 1e-5, "non-integer y: {}", mat[r][n + 1]);
    Some(format!("{x},{y}"))
}

fn part1(inp: &str) -> String {
    solve_for(inp, "SHOVEL").unwrap()
}

fn part2(inp: &str) -> String {
    solve_for(inp, "X").unwrap_or_default()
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
