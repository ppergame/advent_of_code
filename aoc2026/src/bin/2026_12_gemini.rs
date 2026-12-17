use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const N: usize = 0;
const S: usize = 1;
const W: usize = 2;
const E: usize = 3;

struct Schematic {
    size: usize,
    t_idx: usize,
    rec: Vec<Vec<Vec<usize>>>,
    base_dist: Vec<[[Option<u128>; 4]; 4]>,
}

fn parse(inp: &str) -> Schematic {
    let mut paragraphs: Vec<Vec<&str>> = Vec::new();
    let mut cur: Vec<&str> = Vec::new();
    for line in inp.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !cur.is_empty() {
                paragraphs.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(trimmed);
        }
    }
    if !cur.is_empty() {
        paragraphs.push(cur);
    }
    assert_eq!(paragraphs.len() % 3, 0);

    let mut raw_rooms = Vec::new();
    let mut name_to_idx = HashMap::new();
    for chunk in paragraphs.chunks_exact(3) {
        let header = chunk[0][0];
        let name = header
            .strip_prefix("Room \"")
            .and_then(|s| s.strip_suffix("\":"))
            .unwrap()
            .as_bytes()[0];
        let idx = raw_rooms.len();
        name_to_idx.insert(name, idx);
        raw_rooms.push((&chunk[1], &chunk[2]));
    }

    let size = raw_rooms[0].1.len();
    let mid = size / 2;
    let t_idx = name_to_idx[&b'T'];

    let mut rec = Vec::with_capacity(raw_rooms.len());
    let mut base_dist = Vec::with_capacity(raw_rooms.len());

    for (rec_lines, mun_lines) in raw_rooms {
        assert_eq!(rec_lines.len(), size);
        assert_eq!(mun_lines.len(), size);

        let rec_grid: Vec<Vec<usize>> = rec_lines
            .iter()
            .map(|row| {
                assert_eq!(row.len(), size);
                row.bytes().map(|b| name_to_idx[&b]).collect()
            })
            .collect();
        rec.push(rec_grid);

        let mun: Vec<&[u8]> = mun_lines.iter().map(|s| s.as_bytes()).collect();
        // Verify single centered opening on each outer wall.
        let top_open: Vec<usize> = (0..size).filter(|&c| mun[0][c] == b'.').collect();
        let bot_open: Vec<usize> = (0..size).filter(|&c| mun[size - 1][c] == b'.').collect();
        let left_open: Vec<usize> = (0..size).filter(|&r| mun[r][0] == b'.').collect();
        let right_open: Vec<usize> = (0..size).filter(|&r| mun[r][size - 1] == b'.').collect();
        assert_eq!(top_open, [mid]);
        assert_eq!(bot_open, [mid]);
        assert_eq!(left_open, [mid]);
        assert_eq!(right_open, [mid]);

        let doors = [(0, mid), (size - 1, mid), (mid, 0), (mid, size - 1)];
        let mut dmat = [[None; 4]; 4];
        for (d1, &(sr, sc)) in doors.iter().enumerate() {
            let mut dist = vec![vec![None; size]; size];
            let mut q = VecDeque::new();
            dist[sr][sc] = Some(0u128);
            q.push_back((sr, sc));
            while let Some((r, c)) = q.pop_front() {
                let d = dist[r][c].unwrap();
                for (dr, dc) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                    let nr = r.wrapping_add_signed(dr);
                    let nc = c.wrapping_add_signed(dc);
                    if nr < size && nc < size && mun[nr][nc] == b'.' && dist[nr][nc].is_none() {
                        dist[nr][nc] = Some(d + 1);
                        q.push_back((nr, nc));
                    }
                }
            }
            for (d2, &(tr, tc)) in doors.iter().enumerate() {
                if d1 != d2 {
                    dmat[d1][d2] = dist[tr][tc];
                }
            }
        }
        base_dist.push(dmat);
    }

    Schematic {
        size,
        t_idx,
        rec,
        base_dist,
    }
}

fn expand_once(
    size: usize,
    rec: &[Vec<Vec<usize>>],
    dist: &[[[Option<u128>; 4]; 4]],
) -> Vec<[[Option<u128>; 4]; 4]> {
    let mid = size / 2;
    let node_count = size * size * 4;
    let node = |r: usize, c: usize, d: usize| (r * size + c) * 4 + d;
    let center_ports = [
        node(0, mid, N),
        node(size - 1, mid, S),
        node(mid, 0, W),
        node(mid, size - 1, E),
    ];

    let mut is_outer = vec![false; node_count];
    for i in 0..size {
        is_outer[node(0, i, N)] = true;
        is_outer[node(size - 1, i, S)] = true;
        is_outer[node(i, 0, W)] = true;
        is_outer[node(i, size - 1, E)] = true;
    }

    let step_across = |r: usize, c: usize, d: usize| -> Option<usize> {
        match d {
            N if r > 0 => Some(node(r - 1, c, S)),
            S if r + 1 < size => Some(node(r + 1, c, N)),
            W if c > 0 => Some(node(r, c - 1, E)),
            E if c + 1 < size => Some(node(r, c + 1, W)),
            _ => None,
        }
    };

    let mut next_dist = vec![[[None; 4]; 4]; rec.len()];
    let mut visited = vec![false; node_count];
    let mut best = vec![u128::MAX; node_count];

    for (room_idx, grid) in rec.iter().enumerate() {
        // Verify no non-center outer port can reach any other outer port.
        visited.fill(false);
        let mut q = VecDeque::new();
        for start in 0..node_count {
            if !is_outer[start] || visited[start] || center_ports.contains(&start) {
                continue;
            }
            visited[start] = true;
            q.push_back(start);
            while let Some(u) = q.pop_front() {
                let d = u % 4;
                let cell = u / 4;
                let (r, c) = (cell / size, cell % size);
                let sub = grid[r][c];
                for d2 in 0..4 {
                    if dist[sub][d][d2].is_some() {
                        let v = node(r, c, d2);
                        if !visited[v] {
                            assert!(!is_outer[v], "non-center port connects to another outer port");
                            visited[v] = true;
                            q.push_back(v);
                        }
                    }
                }
                if let Some(v) = step_across(r, c, d) {
                    if !visited[v] {
                        assert!(!is_outer[v], "non-center port connects to another outer port");
                        visited[v] = true;
                        q.push_back(v);
                    }
                }
            }
        }

        // Dijkstra from each of the 4 center outer ports.
        let mut dmat = [[None; 4]; 4];
        for (d1, &start) in center_ports.iter().enumerate() {
            best.fill(u128::MAX);
            let mut pq = BinaryHeap::new();
            best[start] = 0;
            pq.push((Reverse(0u128), start));
            while let Some((Reverse(cost), u)) = pq.pop() {
                if cost > best[u] {
                    continue;
                }
                let d = u % 4;
                let cell = u / 4;
                let (r, c) = (cell / size, cell % size);
                let sub = grid[r][c];
                for d2 in 0..4 {
                    if let Some(w) = dist[sub][d][d2] {
                        let v = node(r, c, d2);
                        let nc = cost + w;
                        if nc < best[v] {
                            best[v] = nc;
                            pq.push((Reverse(nc), v));
                        }
                    }
                }
                if let Some(v) = step_across(r, c, d) {
                    let nc = cost + 1;
                    if nc < best[v] {
                        best[v] = nc;
                        pq.push((Reverse(nc), v));
                    }
                }
            }
            for (d2, &target) in center_ports.iter().enumerate() {
                if d1 != d2 && best[target] != u128::MAX {
                    dmat[d1][d2] = Some(best[target]);
                }
            }
        }
        next_dist[room_idx] = dmat;
    }

    next_dist
}

fn part1(inp: &str) -> u128 {
    let sch = parse(inp);
    let mut dist = sch.base_dist;
    // Initial recursive deployment of T (depth 1) + 8 recursive expansions = depth 9.
    for _ in 0..9 {
        dist = expand_once(sch.size, &sch.rec, &dist);
    }
    dist[sch.t_idx][W][E].unwrap()
}

fn part2(_inp: &str) -> &'static str {
    ""
}

xaoc::xaoc! {
    p1: [r#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"# => 19472200],
    p2: [],
}
