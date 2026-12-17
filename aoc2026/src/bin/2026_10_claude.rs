use std::collections::VecDeque;

/// One robot's walled-off compartment, with cells renumbered locally.
struct Comp {
    next: Vec<[usize; 4]>,
    shelter: Vec<bool>,
    start: usize,
}

fn parse_region(region: &str) -> Vec<Comp> {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let mut comps = Vec::new();
    for (r0, row) in grid.iter().enumerate() {
        for (c0, &ch) in row.iter().enumerate() {
            if ch != b'@' {
                continue;
            }
            // flood fill the compartment
            let mut cells = vec![(r0, c0)];
            let mut idx = std::collections::HashMap::from([((r0, c0), 0)]);
            let mut i = 0;
            while i < cells.len() {
                let (r, c) = cells[i];
                for (nr, nc) in [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)] {
                    if grid[nr][nc] != b'#' && !idx.contains_key(&(nr, nc)) {
                        idx.insert((nr, nc), cells.len());
                        cells.push((nr, nc));
                    }
                }
                i += 1;
            }
            let robots = cells.iter().filter(|&&(r, c)| grid[r][c] == b'@').count();
            assert_eq!(robots, 1, "compartment shared by several robots");
            let next = cells
                .iter()
                .map(|&(r, c)| {
                    [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)]
                        .map(|(nr, nc)| idx.get(&(nr, nc)).copied().unwrap_or(idx[&(r, c)]))
                })
                .collect();
            let shelter = cells.iter().map(|&(r, c)| grid[r][c] == b'S').collect();
            comps.push(Comp { next, shelter, start: 0 });
        }
    }
    comps
}

fn regions(inp: &str) -> Vec<Vec<Comp>> {
    inp.split("\n\n").map(parse_region).collect()
}

fn part1(inp: &str) -> u64 {
    regions(inp)
        .iter()
        .map(|comps| {
            comps
                .iter()
                .map(|comp| {
                    let mut dist = vec![u64::MAX; comp.next.len()];
                    dist[comp.start] = 0;
                    let mut q = VecDeque::from([comp.start]);
                    while let Some(u) = q.pop_front() {
                        if comp.shelter[u] {
                            return dist[u];
                        }
                        for v in comp.next[u] {
                            if dist[v] == u64::MAX {
                                dist[v] = dist[u] + 1;
                                q.push_back(v);
                            }
                        }
                    }
                    panic!("no reachable shelter")
                })
                .sum::<u64>()
        })
        .product()
}

/// Exact broadcast distance-to-goal for every joint state of the pair (a, b),
/// via reverse BFS from all (shelter, shelter) states. Index: pa * nb + pb.
fn pair_dist(a: &Comp, b: &Comp) -> Vec<u32> {
    let (na, nb) = (a.next.len(), b.next.len());
    let mut rev = vec![Vec::new(); na * nb];
    for pa in 0..na {
        for pb in 0..nb {
            for d in 0..4 {
                rev[a.next[pa][d] * nb + b.next[pb][d]].push(pa * nb + pb);
            }
        }
    }
    let mut dist = vec![u32::MAX; na * nb];
    let mut q = VecDeque::new();
    for pa in (0..na).filter(|&p| a.shelter[p]) {
        for pb in (0..nb).filter(|&p| b.shelter[p]) {
            dist[pa * nb + pb] = 0;
            q.push_back(pa * nb + pb);
        }
    }
    while let Some(u) = q.pop_front() {
        for &v in &rev[u] {
            if dist[v] == u32::MAX {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    dist
}

fn broadcast(comps: &[Comp]) -> u32 {
    // A dummy partner that is always "in a shelter" turns pair tables into
    // single-robot tables, so a lone robot needs no special case.
    let dummy = Comp { next: vec![[0; 4]], shelter: vec![true], start: 0 };
    let partner = |j: usize| if j < comps.len() { &comps[j] } else { &dummy };
    let n = comps.len();
    let pairs: Vec<(usize, usize, usize, Vec<u32>)> = (0..n)
        .flat_map(|i| (i + 1..=n).map(move |j| (i, j)))
        .map(|(i, j)| {
            let nb = partner(j).next.len();
            (i, j, nb, pair_dist(&comps[i], partner(j)))
        })
        .collect();
    let at = |s: &[usize], j: usize| if j < n { s[j] } else { 0 };
    let h = |s: &Vec<usize>| {
        pairs.iter().map(|(i, j, nb, d)| d[s[*i] * nb + at(s, *j)]).max().unwrap()
    };
    let start: Vec<usize> = comps.iter().map(|c| c.start).collect();
    let (_, cost) = pathfinding::directed::astar::astar(
        &start,
        |s| {
            (0..4)
                .map(|d| {
                    let t: Vec<usize> = s.iter().zip(comps).map(|(&p, c)| c.next[p][d]).collect();
                    (t, 1)
                })
                .collect::<Vec<_>>()
        },
        h,
        |s| s.iter().zip(comps).all(|(&p, c)| c.shelter[p]),
    )
    .expect("unsolvable");
    cost
}

fn part2(inp: &str) -> u64 {
    regions(inp).iter().map(|comps| broadcast(comps) as u64).product()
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
" => 28, r"
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################
" => 36, r"
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
" => 48],
    p2: [r"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
" => 21, r"
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################
" => 16, r"
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
" => 34],
}
