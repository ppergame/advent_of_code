use std::collections::VecDeque;

const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum EdgeState {
    Unknown,
    On,
    Off,
}

#[derive(Clone)]
struct Board {
    rows: usize,
    cols: usize,
    blocked: Vec<bool>,
    total_traces: usize,
    cell_edges: Vec<[Option<usize>; 4]>,
    edge_ends: Vec<(usize, usize)>,
    edges: Vec<EdgeState>,
    on_cnt: Vec<u8>,
    off_cnt: Vec<u8>,
    on_mask: Vec<u8>,
    // For each trace cell that is an endpoint of a chain (on_cnt < 2),
    // other_end[u] is the other endpoint and chain_len[u] is the number of cells in the chain.
    other_end: Vec<usize>,
    chain_len: Vec<usize>,
    closed_loops: usize,
}

impl Board {
    fn from_input(inp: &str, avoid_subtours: bool) -> Self {
        let lines: Vec<&[u8]> = inp.lines().map(|l| l.as_bytes()).collect();
        let rows = lines.len();
        let cols = lines[0].len();
        let n = rows * cols;

        let mut blocked = vec![false; n];
        let mut total_traces = 0;
        for r in 0..rows {
            for c in 0..cols {
                if lines[r][c] == b'#' {
                    blocked[r * cols + c] = true;
                } else {
                    total_traces += 1;
                }
            }
        }

        let mut cell_edges = vec![[None; 4]; n];
        let mut edge_ends = Vec::with_capacity(2 * n);

        // Horizontal edges
        for r in 0..rows {
            for c in 0..cols - 1 {
                let u = r * cols + c;
                let v = u + 1;
                let eid = edge_ends.len();
                edge_ends.push((u, v));
                cell_edges[u][RIGHT] = Some(eid);
                cell_edges[v][LEFT] = Some(eid);
            }
        }
        // Vertical edges
        for r in 0..rows - 1 {
            for c in 0..cols {
                let u = r * cols + c;
                let v = u + cols;
                let eid = edge_ends.len();
                edge_ends.push((u, v));
                cell_edges[u][DOWN] = Some(eid);
                cell_edges[v][UP] = Some(eid);
            }
        }

        let num_edges = edge_ends.len();
        let edges = vec![EdgeState::Unknown; num_edges];
        let on_cnt = vec![0u8; n];
        let mut off_cnt = vec![0u8; n];
        let on_mask = vec![0u8; n];
        for u in 0..n {
            for d in 0..4 {
                if cell_edges[u][d].is_none() {
                    off_cnt[u] += 1;
                }
            }
        }

        let other_end: Vec<usize> = (0..n).collect();
        let chain_len = vec![1usize; n];

        let mut board = Board {
            rows,
            cols,
            blocked,
            total_traces,
            cell_edges,
            edge_ends,
            edges,
            on_cnt,
            off_cnt,
            on_mask,
            other_end,
            chain_len,
            closed_loops: 0,
        };

        let mut queue = VecDeque::new();
        // Obstructions force all incident edges Off
        for u in 0..n {
            if board.blocked[u] {
                for d in 0..4 {
                    if let Some(eid) = board.cell_edges[u][d] {
                        queue.push_back((eid, EdgeState::Off));
                    }
                }
            }
        }

        // Known pipes
        for r in 0..rows {
            for c in 0..cols {
                let u = r * cols + c;
                let mask: Option<u8> = match lines[r][c] {
                    b'|' => Some((1 << UP) | (1 << DOWN)),
                    b'-' => Some((1 << LEFT) | (1 << RIGHT)),
                    b'F' => Some((1 << DOWN) | (1 << RIGHT)),
                    b'7' => Some((1 << DOWN) | (1 << LEFT)),
                    b'L' => Some((1 << UP) | (1 << RIGHT)),
                    b'J' => Some((1 << UP) | (1 << LEFT)),
                    b'.' | b'#' => None,
                    other => panic!("unexpected char {}", other as char),
                };
                if let Some(m) = mask {
                    for d in 0..4 {
                        if let Some(eid) = board.cell_edges[u][d] {
                            let st = if (m & (1 << d)) != 0 {
                                EdgeState::On
                            } else {
                                EdgeState::Off
                            };
                            queue.push_back((eid, st));
                        }
                    }
                }
            }
        }

        let ok = board.apply_queue(queue, avoid_subtours, true);
        assert!(ok, "initial board inconsistent");
        board
    }

    fn edge_between(&self, u: usize, v: usize) -> Option<usize> {
        for d in 0..4 {
            if let Some(eid) = self.cell_edges[u][d] {
                let (a, b) = self.edge_ends[eid];
                if (a == u && b == v) || (a == v && b == u) {
                    return Some(eid);
                }
            }
        }
        None
    }

    fn dir_of(&self, u: usize, eid: usize) -> usize {
        for d in 0..4 {
            if self.cell_edges[u][d] == Some(eid) {
                return d;
            }
        }
        unreachable!()
    }

    fn apply_queue(
        &mut self,
        mut edge_q: VecDeque<(usize, EdgeState)>,
        avoid_subtours: bool,
        seed_all: bool,
    ) -> bool {
        let mut cell_q = VecDeque::new();
        if seed_all {
            for u in 0..self.blocked.len() {
                if !self.blocked[u] {
                    cell_q.push_back(u);
                    if avoid_subtours && self.on_cnt[u] < 2 {
                        let o = self.other_end[u];
                        if u < o && self.chain_len[u] < self.total_traces {
                            if let Some(eid) = self.edge_between(u, o) {
                                if self.edges[eid] == EdgeState::Unknown {
                                    edge_q.push_back((eid, EdgeState::Off));
                                }
                            }
                        }
                    }
                }
            }
        }

        while !edge_q.is_empty() || !cell_q.is_empty() {
            while let Some((eid, st)) = edge_q.pop_front() {
                match self.edges[eid] {
                    cur if cur == st => continue,
                    EdgeState::Unknown => {}
                    _ => return false,
                }
                self.edges[eid] = st;
                let (u, v) = self.edge_ends[eid];
                match st {
                    EdgeState::On => {
                        if self.blocked[u] || self.blocked[v] {
                            return false;
                        }
                        let du = self.dir_of(u, eid);
                        let dv = self.dir_of(v, eid);
                        self.on_cnt[u] += 1;
                        self.on_cnt[v] += 1;
                        self.on_mask[u] |= 1 << du;
                        self.on_mask[v] |= 1 << dv;
                        if self.on_cnt[u] > 2 || self.on_cnt[v] > 2 {
                            return false;
                        }

                        // Update chains
                        let a = self.other_end[u];
                        let b = self.other_end[v];
                        if a == v {
                            let len = self.chain_len[u];
                            self.closed_loops += 1;
                            if avoid_subtours && len < self.total_traces {
                                return false;
                            }
                        } else {
                            let len = self.chain_len[u] + self.chain_len[v];
                            self.other_end[a] = b;
                            self.other_end[b] = a;
                            self.chain_len[a] = len;
                            self.chain_len[b] = len;

                            if avoid_subtours {
                                if len < self.total_traces {
                                    if let Some(e_ab) = self.edge_between(a, b) {
                                        if self.edges[e_ab] == EdgeState::Unknown {
                                            edge_q.push_back((e_ab, EdgeState::Off));
                                        }
                                    }
                                }
                                if len < self.total_traces - 1 {
                                    let ra = a / self.cols;
                                    let ca = a % self.cols;
                                    let rb = b / self.cols;
                                    let cb = b % self.cols;
                                    let dr = ra.abs_diff(rb);
                                    let dc = ca.abs_diff(cb);
                                    if dr + dc == 2 {
                                        if dr == 2 {
                                            let w = ((ra + rb) / 2) * self.cols + ca;
                                            if !self.blocked[w] {
                                                cell_q.push_back(w);
                                            }
                                        } else if dc == 2 {
                                            let w = ra * self.cols + (ca + cb) / 2;
                                            if !self.blocked[w] {
                                                cell_q.push_back(w);
                                            }
                                        } else {
                                            let w1 = ra * self.cols + cb;
                                            let w2 = rb * self.cols + ca;
                                            if !self.blocked[w1] {
                                                cell_q.push_back(w1);
                                            }
                                            if !self.blocked[w2] {
                                                cell_q.push_back(w2);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        cell_q.push_back(u);
                        cell_q.push_back(v);
                    }
                    EdgeState::Off => {
                        self.off_cnt[u] += 1;
                        self.off_cnt[v] += 1;
                        if !self.blocked[u] {
                            if self.off_cnt[u] > 2 {
                                return false;
                            }
                            cell_q.push_back(u);
                        }
                        if !self.blocked[v] {
                            if self.off_cnt[v] > 2 {
                                return false;
                            }
                            cell_q.push_back(v);
                        }
                    }
                    EdgeState::Unknown => unreachable!(),
                }
            }

            while let Some(u) = cell_q.pop_front() {
                if self.blocked[u] {
                    continue;
                }
                if self.on_cnt[u] > 2 || self.off_cnt[u] > 2 {
                    return false;
                }
                if self.on_cnt[u] + self.off_cnt[u] == 4 {
                    continue;
                }
                if self.on_cnt[u] == 2 {
                    for d in 0..4 {
                        if let Some(eid) = self.cell_edges[u][d] {
                            if self.edges[eid] == EdgeState::Unknown {
                                edge_q.push_back((eid, EdgeState::Off));
                            }
                        }
                    }
                } else if self.off_cnt[u] == 2 {
                    for d in 0..4 {
                        if let Some(eid) = self.cell_edges[u][d] {
                            if self.edges[eid] == EdgeState::Unknown {
                                edge_q.push_back((eid, EdgeState::On));
                            }
                        }
                    }
                } else if avoid_subtours && self.on_cnt[u] == 0 && self.off_cnt[u] == 1 {
                    // 3 unknown neighbors; if two are endpoints of the same chain of len < total_traces - 1,
                    // they cannot both connect to u, so the 3rd unknown edge MUST be On.
                    let mut unks = [(0usize, 0usize); 3];
                    let mut k = 0;
                    for d in 0..4 {
                        if let Some(eid) = self.cell_edges[u][d] {
                            if self.edges[eid] == EdgeState::Unknown {
                                let (a, b) = self.edge_ends[eid];
                                let nbr = if a == u { b } else { a };
                                unks[k] = (eid, nbr);
                                k += 1;
                            }
                        }
                    }
                    if k == 3 {
                        for (i, j, third) in [(0, 1, 2), (0, 2, 1), (1, 2, 0)] {
                            let ni = unks[i].1;
                            let nj = unks[j].1;
                            if self.on_cnt[ni] < 2
                                && self.on_cnt[nj] < 2
                                && self.other_end[ni] == nj
                                && self.chain_len[ni] < self.total_traces - 1
                            {
                                edge_q.push_back((unks[third].0, EdgeState::On));
                            }
                        }
                    }
                }
            }
        }
        true
    }

    fn set_edge(&mut self, eid: usize, st: EdgeState, avoid_subtours: bool) -> bool {
        let mut q = VecDeque::new();
        q.push_back((eid, st));
        self.apply_queue(q, avoid_subtours, false)
    }

    fn is_connected_possible(&self) -> bool {
        // Check that all trace cells are in one connected component in (On | Unknown) graph
        let n = self.blocked.len();
        let Some(start) = (0..n).find(|&u| !self.blocked[u]) else {
            return true;
        };
        let mut vis = vec![false; n];
        let mut stack = vec![start];
        vis[start] = true;
        let mut count = 0;
        while let Some(u) = stack.pop() {
            count += 1;
            for d in 0..4 {
                if let Some(eid) = self.cell_edges[u][d] {
                    if self.edges[eid] != EdgeState::Off {
                        let (a, b) = self.edge_ends[eid];
                        let v = if a == u { b } else { a };
                        if !self.blocked[v] && !vis[v] {
                            vis[v] = true;
                            stack.push(v);
                        }
                    }
                }
            }
        }
        count == self.total_traces
    }

    fn dfs(&mut self) -> bool {
        if !self.is_connected_possible() {
            return false;
        }

        // Find the most constrained unknown edge (prefer cell with on_cnt + off_cnt == 2, i.e. 2 unknowns,
        // especially on_cnt == 1 and off_cnt == 1)
        let mut best_edge = None;
        let mut best_score = u8::MAX;
        for u in 0..self.blocked.len() {
            if self.blocked[u] {
                continue;
            }
            let unk = 4 - self.on_cnt[u] - self.off_cnt[u];
            if unk == 0 {
                continue;
            }
            let score = unk * 2 - if self.on_cnt[u] == 1 { 1 } else { 0 };
            if score < best_score {
                for d in 0..4 {
                    if let Some(eid) = self.cell_edges[u][d] {
                        if self.edges[eid] == EdgeState::Unknown {
                            best_score = score;
                            best_edge = Some(eid);
                            break;
                        }
                    }
                }
                if best_score == 3 {
                    break;
                }
            }
        }

        let Some(eid) = best_edge else {
            return self.closed_loops == 1;
        };

        for st in [EdgeState::On, EdgeState::Off] {
            let mut next = self.clone();
            if next.set_edge(eid, st, true) && next.dfs() {
                *self = next;
                return true;
            }
        }
        false
    }

    fn score(&self) -> u64 {
        let mut total = 0u64;
        for r in 0..self.rows {
            for c in 0..self.cols {
                let u = r * self.cols + c;
                if self.blocked[u] || self.on_cnt[u] != 2 {
                    continue;
                }
                let base: u64 = match self.on_mask[u] {
                    m if m == (1 << UP) | (1 << DOWN) => 2,
                    m if m == (1 << LEFT) | (1 << RIGHT) => 3,
                    m if m == (1 << DOWN) | (1 << RIGHT) => 5,
                    m if m == (1 << DOWN) | (1 << LEFT) => 7,
                    m if m == (1 << UP) | (1 << RIGHT) => 11,
                    m if m == (1 << UP) | (1 << LEFT) => 13,
                    other => panic!("invalid mask {other}"),
                };
                let pos_factor = 1 + r as u64 + 1000 * c as u64;
                total += base * pos_factor;
            }
        }
        total
    }
}

fn part1(inp: &str) -> u64 {
    Board::from_input(inp, false).score()
}

fn part2(inp: &str) -> u64 {
    let mut board = Board::from_input(inp, true);
    assert!(board.dfs());
    board.score()
}

xaoc::xaoc! {
    p1: [
        r"
...#..
......
F...F.
L..7..
......
...#..
" => 290521,
        r"
F-7
|#|
L-J
" => 50104,
        r"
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
" => 1853455,
    ],
    p2: [
        r"
...#..
......
F...F.
L..7..
......
...#..
" => 662985,
        r"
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
" => 2663193,
    ],
}
