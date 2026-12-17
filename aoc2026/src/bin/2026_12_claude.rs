use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

// Doors, in the order N, E, S, W. Every room (mundane or recursive) is treated as a tile with one
// door at the middle of each side; `Doors` holds step counts between them (None = unreachable).
type Doors = [[Option<u64>; 4]; 4];
const N: usize = 0;
const E: usize = 1;
const S: usize = 2;
const W: usize = 3;

struct Room {
    template: Vec<Vec<char>>,
    mundane: Vec<Vec<bool>>, // true = floor
}

fn parse(inp: &str) -> HashMap<char, Room> {
    let mut rooms = HashMap::new();
    let mut lines = inp.lines().filter(|l| !l.is_empty()).peekable();
    while let Some(header) = lines.next() {
        let name = header.strip_prefix("Room \"").unwrap().chars().next().unwrap();
        let n = lines.peek().unwrap().len();
        let template = lines.by_ref().take(n).map(|l| l.chars().collect()).collect();
        let mundane = lines.by_ref().take(n).map(|l| l.chars().map(|c| c == '.').collect()).collect();
        rooms.insert(name, Room { template, mundane });
    }
    rooms
}

/// Door cell (row, col) on each side of an n×n grid.
fn door_cells(n: usize) -> [(usize, usize); 4] {
    let m = n / 2;
    [(0, m), (m, n - 1), (n - 1, m), (m, 0)]
}

fn mundane_doors(grid: &[Vec<bool>]) -> Doors {
    let n = grid.len();
    let doors = door_cells(n);
    let border: Vec<(usize, usize)> = (0..n)
        .flat_map(|i| [(0, i), (n - 1, i), (i, 0), (i, n - 1)])
        .filter(|&(r, c)| grid[r][c])
        .collect();
    assert!(border.iter().all(|cell| doors.contains(cell)), "opening off the middle of a wall");
    assert!(doors.iter().all(|&(r, c)| grid[r][c]), "missing door");

    let mut out = [[None; 4]; 4];
    for (from, &start) in doors.iter().enumerate() {
        let mut dist = vec![vec![None; n]; n];
        dist[start.0][start.1] = Some(0u64);
        let mut queue = std::collections::VecDeque::from([start]);
        while let Some((r, c)) = queue.pop_front() {
            let d = dist[r][c].unwrap();
            for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc)) else {
                    continue;
                };
                if nr < n && nc < n && grid[nr][nc] && dist[nr][nc].is_none() {
                    dist[nr][nc] = Some(d + 1);
                    queue.push_back((nr, nc));
                }
            }
        }
        for (to, &(r, c)) in doors.iter().enumerate() {
            out[from][to] = dist[r][c];
        }
    }
    out
}

/// Distances between the doors of `template`, each cell a tile with door distances `child`.
///
/// Sound only if no child leaks a path through the part of its wall away from the middle door.
/// The same must then hold for this room, or the parent level's tile model is wrong, so this
/// asserts it: no boundary door other than the four middle ones reaches another boundary door.
fn composite_doors(template: &[Vec<char>], child: &HashMap<char, Doors>) -> Doors {
    let n = template.len();
    let node = |r: usize, c: usize, d: usize| (r * n + c) * 4 + d;
    let mut adj: Vec<Vec<(usize, u64)>> = vec![vec![]; n * n * 4];
    for r in 0..n {
        for c in 0..n {
            let doors = &child[&template[r][c]];
            for a in 0..4 {
                for b in 0..4 {
                    if let (true, Some(d)) = (a != b, doors[a][b]) {
                        adj[node(r, c, a)].push((node(r, c, b), d));
                    }
                }
            }
            if c + 1 < n {
                adj[node(r, c, E)].push((node(r, c + 1, W), 1));
                adj[node(r, c + 1, W)].push((node(r, c, E), 1));
            }
            if r + 1 < n {
                adj[node(r, c, S)].push((node(r + 1, c, N), 1));
                adj[node(r + 1, c, N)].push((node(r, c, S), 1));
            }
        }
    }

    let dijkstra = |start: usize| {
        let mut dist = vec![u64::MAX; adj.len()];
        dist[start] = 0;
        let mut heap = BinaryHeap::from([Reverse((0, start))]);
        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue;
            }
            for &(v, w) in &adj[u] {
                if d + w < dist[v] {
                    dist[v] = d + w;
                    heap.push(Reverse((d + w, v)));
                }
            }
        }
        dist
    };

    let boundary: Vec<usize> = (0..n)
        .flat_map(|i| [node(0, i, N), node(i, n - 1, E), node(n - 1, i, S), node(i, 0, W)])
        .collect();
    let cells = door_cells(n);
    let middle: [usize; 4] = std::array::from_fn(|d| node(cells[d].0, cells[d].1, d));
    for &b in &boundary {
        if middle.contains(&b) {
            continue;
        }
        let dist = dijkstra(b);
        assert!(
            boundary.iter().all(|&o| o == b || dist[o] == u64::MAX),
            "off-middle boundary door is live"
        );
    }

    let mut out = [[None; 4]; 4];
    for from in 0..4 {
        let dist = dijkstra(middle[from]);
        for to in 0..4 {
            out[from][to] = (dist[middle[to]] != u64::MAX).then_some(dist[middle[to]]);
        }
    }
    out
}

fn solve(inp: &str, expansions: usize) -> u64 {
    let rooms = parse(inp);
    let mut doors: HashMap<char, Doors> =
        rooms.iter().map(|(&name, room)| (name, mundane_doors(&room.mundane))).collect();
    // The initial recursive deployment counts as one level on top of the expansions.
    for _ in 0..=expansions {
        doors = rooms.iter().map(|(&name, room)| (name, composite_doors(&room.template, &doors))).collect();
    }
    doors[&'T'][W][E].unwrap()
}

fn part1(inp: &str) -> u64 {
    solve(inp, 8)
}

fn part2(_inp: &str) -> &'static str {
    "no puzzle"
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
