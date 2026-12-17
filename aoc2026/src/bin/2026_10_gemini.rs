use hashbrown::HashMap;
use std::collections::VecDeque;

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const OPP: [usize; 4] = [1, 0, 3, 2];

struct Maze {
    n: usize,
    start: usize,
    goal: usize,
    trans: Vec<[usize; 4]>,
    dist: Vec<u16>,
    dcounts: Vec<[u16; 4]>,
    is_tree: bool,
}

fn parse_region(block: &str) -> Vec<Maze> {
    let grid: Vec<&[u8]> = block.trim().lines().map(|l| l.as_bytes()).collect();
    let h = grid.len();
    let w = grid[0].len();
    let mut seen = vec![vec![false; w]; h];
    let mut mazes = Vec::new();

    for r in 0..h {
        for c in 0..w {
            if grid[r][c] == b'#' || seen[r][c] {
                continue;
            }
            let mut cells = Vec::new();
            let mut idx_map = HashMap::new();
            let mut q = VecDeque::new();
            seen[r][c] = true;
            q.push_back((r, c));
            while let Some((x, y)) = q.pop_front() {
                let id = cells.len();
                cells.push((x, y));
                idx_map.insert((x, y), id);
                for &(dx, dy) in &DIRS {
                    let nx = x.wrapping_add_signed(dx);
                    let ny = y.wrapping_add_signed(dy);
                    if nx < h && ny < w && grid[nx][ny] != b'#' && !seen[nx][ny] {
                        seen[nx][ny] = true;
                        q.push_back((nx, ny));
                    }
                }
            }

            let n = cells.len();
            let mut start = None;
            let mut goal = None;
            let mut trans = vec![[0usize; 4]; n];
            let mut edge_double = 0usize;
            for (i, &(x, y)) in cells.iter().enumerate() {
                match grid[x][y] {
                    b'@' => {
                        assert!(start.is_none());
                        start = Some(i);
                    }
                    b'S' => {
                        assert!(goal.is_none());
                        goal = Some(i);
                    }
                    _ => {}
                }
                for (d, &(dx, dy)) in DIRS.iter().enumerate() {
                    let nx = x.wrapping_add_signed(dx);
                    let ny = y.wrapping_add_signed(dy);
                    if let Some(&j) = idx_map.get(&(nx, ny)) {
                        trans[i][d] = j;
                        edge_double += 1;
                    } else {
                        trans[i][d] = i;
                    }
                }
            }
            let start = start.expect("robot");
            let goal = goal.expect("shelter");
            let is_tree = edge_double / 2 + 1 == n;

            let mut dist = vec![u16::MAX; n];
            let mut dcounts = vec![[0u16; 4]; n];
            dist[goal] = 0;
            let mut bq = VecDeque::new();
            bq.push_back(goal);
            while let Some(u) = bq.pop_front() {
                for d in 0..4 {
                    let v = trans[u][d];
                    if v != u && dist[v] == u16::MAX {
                        dist[v] = dist[u] + 1;
                        let mut dc = dcounts[u];
                        dc[OPP[d]] += 1;
                        dcounts[v] = dc;
                        bq.push_back(v);
                    }
                }
            }

            mazes.push(Maze {
                n,
                start,
                goal,
                trans,
                dist,
                dcounts,
                is_tree,
            });
        }
    }
    mazes
}

fn build_rev(m: &Maze) -> Vec<[Vec<usize>; 4]> {
    let mut rev = vec![[const { Vec::new() }; 4]; m.n];
    for u in 0..m.n {
        for d in 0..4 {
            rev[m.trans[u][d]][d].push(u);
        }
    }
    rev
}

fn pair_pdb(m1: &Maze, m2: &Maze) -> Vec<u16> {
    let n1 = m1.n;
    let n2 = m2.n;
    let rev1 = build_rev(m1);
    let rev2 = build_rev(m2);
    let mut dist = vec![u16::MAX; n1 * n2];
    let goal = m1.goal * n2 + m2.goal;
    dist[goal] = 0;
    let mut q = VecDeque::new();
    q.push_back((m1.goal, m2.goal));
    while let Some((u1, u2)) = q.pop_front() {
        let cd = dist[u1 * n2 + u2];
        for d in 0..4 {
            for &v1 in &rev1[u1][d] {
                for &v2 in &rev2[u2][d] {
                    let idx = v1 * n2 + v2;
                    if dist[idx] == u16::MAX {
                        dist[idx] = cd + 1;
                        q.push_back((v1, v2));
                    }
                }
            }
        }
    }
    dist
}

fn solve_region_p2(mazes: &[Maze]) -> u64 {
    let k = mazes.len();
    if k == 1 {
        return mazes[0].dist[mazes[0].start] as u64;
    }

    let max_n = mazes.iter().map(|m| m.n).max().unwrap();
    let bits = (usize::BITS - (max_n - 1).leading_zeros()).max(1) as usize;
    assert!(bits * k <= 64);
    let mask = (1u64 << bits) - 1;

    let pack = |pos: &[usize]| -> u64 {
        let mut s = 0u64;
        for (i, &p) in pos.iter().enumerate() {
            s |= (p as u64) << (i * bits);
        }
        s
    };

    let all_trees = mazes.iter().all(|m| m.is_tree);

    let mut pairs: Vec<(usize, usize, usize, Vec<u16>)> = Vec::new();
    for i in 0..k {
        for j in (i + 1)..k {
            if mazes[i].n * mazes[j].n <= 200_000 {
                let pdb = pair_pdb(&mazes[i], &mazes[j]);
                pairs.push((i, j, mazes[j].n, pdb));
            }
        }
    }

    let heuristic = |pos: &[usize]| -> u16 {
        let mut h = 0u16;
        if all_trees {
            let mut md = [0u16; 4];
            for (i, &p) in pos.iter().enumerate() {
                let dc = mazes[i].dcounts[p];
                for d in 0..4 {
                    if dc[d] > md[d] {
                        md[d] = dc[d];
                    }
                }
            }
            h = md[0] + md[1] + md[2] + md[3];
        } else {
            for (i, &p) in pos.iter().enumerate() {
                h = h.max(mazes[i].dist[p]);
            }
        }
        for &(i, j, nj, ref pdb) in &pairs {
            let d = pdb[pos[i] * nj + pos[j]];
            if d > h {
                h = d;
            }
        }
        h
    };

    let start_pos: Vec<usize> = mazes.iter().map(|m| m.start).collect();
    let goal_pos: Vec<usize> = mazes.iter().map(|m| m.goal).collect();
    let start = pack(&start_pos);
    let goal = pack(&goal_pos);

    let mut dist: HashMap<u64, u16> = HashMap::new();
    dist.insert(start, 0);
    let h0 = heuristic(&start_pos) as usize;
    let mut buckets: Vec<Vec<(u64, u16)>> = vec![Vec::new(); h0 + 1];
    buckets[h0].push((start, 0));

    let mut cur_f = h0;
    let mut pos = vec![0usize; k];
    let mut npos = vec![0usize; k];

    loop {
        while cur_f < buckets.len() && buckets[cur_f].is_empty() {
            cur_f += 1;
        }
        let (s, g) = buckets[cur_f].pop().expect("no solution");
        if g != dist[&s] {
            continue;
        }
        if s == goal {
            return g as u64;
        }
        for i in 0..k {
            pos[i] = ((s >> (i * bits)) & mask) as usize;
        }
        let ng = g + 1;
        for d in 0..4 {
            let mut ns = 0u64;
            for i in 0..k {
                let np = mazes[i].trans[pos[i]][d];
                npos[i] = np;
                ns |= (np as u64) << (i * bits);
            }
            if ns == s {
                continue;
            }
            let better = match dist.get(&ns) {
                Some(&old) => ng < old,
                None => true,
            };
            if better {
                dist.insert(ns, ng);
                let nh = heuristic(&npos);
                if nh == u16::MAX {
                    continue;
                }
                let nf = ng as usize + nh as usize;
                if nf >= buckets.len() {
                    buckets.resize_with(nf + 1, Vec::new);
                }
                buckets[nf].push((ns, ng));
            }
        }
    }
}

fn part1(inp: &str) -> u64 {
    inp.split("\n\n")
        .map(|block| {
            parse_region(block)
                .iter()
                .map(|m| m.dist[m.start] as u64)
                .sum::<u64>()
        })
        .product()
}

fn part2(inp: &str) -> u64 {
    inp.split("\n\n")
        .map(|block| solve_region_p2(&parse_region(block)))
        .product()
}

xaoc::xaoc! {
    p1: [r"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
" => 48384],
    p2: [r"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
" => 11424],
}
