// Edge-based model: every open cell needs exactly two "on" edges.
// Part 1 is plain local propagation; part 2 adds the no-premature-loop rule
// (a Hamiltonian cycle over all open cells) and backtracks when stuck.

const UNK: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;

// Directions: up, right, down, left.
const DR: [isize; 4] = [-1, 0, 1, 0];
const DC: [isize; 4] = [0, 1, 0, -1];

fn tile_dirs(ch: u8) -> Option<[usize; 2]> {
    Some(match ch {
        b'|' => [0, 2],
        b'-' => [1, 3],
        b'F' => [1, 2],
        b'7' => [2, 3],
        b'L' => [0, 1],
        b'J' => [0, 3],
        _ => return None,
    })
}

fn tile_cost(dirs: [bool; 4]) -> u64 {
    match dirs {
        [true, false, true, false] => 2,
        [false, true, false, true] => 3,
        [false, true, true, false] => 5,
        [false, false, true, true] => 7,
        [true, true, false, false] => 11,
        [true, false, false, true] => 13,
        _ => unreachable!(),
    }
}

struct Board {
    h: usize,
    w: usize,
    open: Vec<bool>,
    n_open: usize,
    // Edge id per (cell, dir); None means permanently off (wall, edge, obstruction).
    edge: Vec<[Option<usize>; 4]>,
    ends: Vec<[usize; 2]>,
    fixed: Vec<(usize, u8)>,
}

impl Board {
    fn parse(inp: &str) -> Board {
        let g: Vec<&[u8]> = inp.lines().map(str::as_bytes).collect();
        let (h, w) = (g.len(), g[0].len());
        let open: Vec<bool> = g.iter().flat_map(|row| row.iter().map(|&c| c != b'#')).collect();
        let mut edge = vec![[None; 4]; h * w];
        let mut ends = vec![];
        for r in 0..h {
            for c in 0..w {
                let a = r * w + c;
                // Only create right and down edges; mirror them onto the neighbor.
                for d in [1, 2] {
                    let (nr, nc) = (r as isize + DR[d], c as isize + DC[d]);
                    if nr as usize >= h || nc as usize >= w {
                        continue;
                    }
                    let b = nr as usize * w + nc as usize;
                    if open[a] && open[b] {
                        edge[a][d] = Some(ends.len());
                        edge[b][(d + 2) % 4] = Some(ends.len());
                        ends.push([a, b]);
                    }
                }
            }
        }
        let mut fixed = vec![];
        for (a, &ch) in g.iter().flat_map(|row| row.iter()).enumerate() {
            if let Some(ds) = tile_dirs(ch) {
                for d in 0..4 {
                    fixed.push((a, d as u8 | if ds.contains(&d) { ON << 4 } else { OFF << 4 }));
                }
            }
        }
        let n_open = open.iter().filter(|&&o| o).count();
        Board { h, w, open, n_open, edge, ends, fixed }
    }

    fn cost(&self, st: &State, a: usize) -> Option<u64> {
        let dirs: [bool; 4] = std::array::from_fn(|d| self.edge[a][d].is_some_and(|e| st.es[e] == ON));
        if dirs.iter().filter(|&&x| x).count() != 2 {
            return None;
        }
        let (r, c) = (a / self.w, a % self.w);
        Some(tile_cost(dirs) * (1 + r as u64 + 1000 * c as u64))
    }
}

#[derive(Clone)]
struct State {
    es: Vec<u8>,
    // For a path endpoint (degree 0 or 1), the cell at the other end of its path.
    other_end: Vec<usize>,
    on_count: usize,
    queue: Vec<usize>,
}

struct Contradiction;

impl State {
    fn new(b: &Board) -> State {
        State {
            es: vec![UNK; b.ends.len()],
            other_end: (0..b.h * b.w).collect(),
            on_count: 0,
            queue: (0..b.h * b.w).filter(|&a| b.open[a]).collect(),
        }
    }

    fn set(&mut self, b: &Board, e: usize, v: u8, loops: bool) -> Result<(), Contradiction> {
        if self.es[e] == v {
            return Ok(());
        }
        if self.es[e] != UNK {
            return Err(Contradiction);
        }
        self.es[e] = v;
        let [x, y] = b.ends[e];
        self.queue.extend([x, y]);
        if v == ON {
            self.on_count += 1;
            let (ex, ey) = (self.other_end[x], self.other_end[y]);
            if ex == y {
                // Closed a loop; only acceptable if it's the whole board.
                if loops && self.on_count != b.n_open {
                    return Err(Contradiction);
                }
            } else {
                self.other_end[ex] = ey;
                self.other_end[ey] = ex;
                self.queue.extend([ex, ey]);
            }
        }
        Ok(())
    }

    fn propagate(&mut self, b: &Board, loops: bool) -> Result<(), Contradiction> {
        while let Some(a) = self.queue.pop() {
            let es: Vec<usize> = b.edge[a].iter().flatten().copied().collect();
            let on = es.iter().filter(|&&e| self.es[e] == ON).count();
            let unk: Vec<usize> = es.iter().copied().filter(|&e| self.es[e] == UNK).collect();
            if on > 2 || on + unk.len() < 2 {
                return Err(Contradiction);
            }
            if on == 2 {
                for &e in &unk {
                    self.set(b, e, OFF, loops)?;
                }
            } else if on + unk.len() == 2 {
                for &e in &unk {
                    self.set(b, e, ON, loops)?;
                }
            } else if loops && on == 1 {
                let partner = self.other_end[a];
                for &e in &unk {
                    let [x, y] = b.ends[e];
                    let n = if x == a { y } else { x };
                    if n == partner && self.on_count + 1 != b.n_open {
                        self.set(b, e, OFF, loops)?;
                    }
                }
            }
        }
        Ok(())
    }
}

fn initial(b: &Board, loops: bool) -> State {
    let mut st = State::new(b);
    for &(a, packed) in &b.fixed {
        let (d, v) = ((packed & 0xf) as usize, packed >> 4);
        match b.edge[a][d] {
            Some(e) => st.set(b, e, v, loops).ok().unwrap(),
            None => assert_eq!(v, OFF, "fixed tile points into a wall"),
        }
    }
    st.propagate(b, loops).ok().unwrap();
    st
}

fn total(b: &Board, st: &State) -> u64 {
    (0..b.h * b.w).filter(|&a| b.open[a]).filter_map(|a| b.cost(st, a)).sum()
}

fn part1(inp: &str) -> u64 {
    let b = Board::parse(inp);
    total(&b, &initial(&b, false))
}

fn solve(b: &Board, st: State) -> Option<State> {
    // Branch on an unknown edge of the cell with the fewest unknown edges.
    let pick = (0..b.h * b.w)
        .filter(|&a| b.open[a])
        .filter_map(|a| {
            let unk: Vec<usize> = b.edge[a].iter().flatten().copied().filter(|&e| st.es[e] == UNK).collect();
            (!unk.is_empty()).then(|| (unk.len(), unk[0]))
        })
        .min();
    let Some((_, e)) = pick else { return Some(st) };
    for v in [ON, OFF] {
        let mut next = st.clone();
        if next.set(b, e, v, true).is_ok() && next.propagate(b, true).is_ok() {
            if let Some(done) = solve(b, next) {
                return Some(done);
            }
        }
    }
    None
}

fn part2(inp: &str) -> u64 {
    let b = Board::parse(inp);
    let st = solve(&b, initial(&b, true)).expect("no solution");
    total(&b, &st)
}

xaoc::xaoc! {
    p1: [r"
...#..
......
F...F.
L..7..
......
...#..
" => 290521, r"
F-7
|#|
L-J
" => 50104, r"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
" => 1853455],
    p2: [r"
...#..
......
F...F.
L..7..
......
...#..
" => 662985, r"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
" => 2663193],
}
