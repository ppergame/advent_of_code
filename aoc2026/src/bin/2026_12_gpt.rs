use itertools::Itertools;
use petgraph::{algo::dijkstra, graphmap::UnGraphMap};
use std::collections::HashMap;

type Point = (u64, u64);
type Paths = Vec<(Point, Point, u64)>;

fn assemble(layout: &str, tiles: &HashMap<u8, Paths>, size: u64) -> Paths {
    let stride = size / layout.lines().count() as u64;
    let mut graph = UnGraphMap::<Point, u64>::new();
    for (y, row) in layout.lines().enumerate() {
        for (x, name) in row.bytes().enumerate() {
            let place = |(i, j): Point| (x as u64 * stride + i, y as u64 * stride + j);
            for &(a, b, steps) in &tiles[&name] {
                graph.add_edge(place(a), place(b), steps);
            }
        }
    }

    // A path through this tile can only enter and leave at its boundary.
    // Discard dead ends and retain every reachable pair of distinct doors.
    let doors = graph
        .nodes()
        .filter(|&(x, y)| x == 0 || y == 0 || x == size || y == size)
        .collect_vec();
    let mut paths = Vec::new();
    for (i, &a) in doors.iter().enumerate() {
        let distances = dijkstra(&graph, a, None, |(_, _, &cost)| cost);
        for b in &doors[..i] {
            if let Some(&steps) = distances.get(b) {
                paths.push((a, *b, steps));
            }
        }
    }
    paths
}

fn part1(inp: &str) -> u64 {
    let rooms: HashMap<_, _> = inp
        .split("\n\n\n")
        .map(|block| {
            let (header, recursive, mundane) = block.split("\n\n").collect_tuple().unwrap();
            (header.as_bytes()[6], (mundane, recursive))
        })
        .collect();

    // Doubled coordinates put doors at edge midpoints shared by adjacent
    // cells. Crossing a floor cell costs one, including both half-steps.
    let floor = [(0, 1), (1, 0), (2, 1), (1, 2)]
        .into_iter()
        .array_combinations()
        .map(|[a, b]| (a, b, 1))
        .collect();
    let mut tiles = HashMap::from([(b'.', floor), (b'#', vec![])]);
    let (mundane, recursive) = rooms[&b'T'];
    let mut size = 2 * mundane.lines().count() as u64;
    let scale = recursive.lines().count() as u64;

    // Build mundane rooms, then eight expansions and the initial T layout.
    for depth in 0..=8 {
        tiles = rooms
            .iter()
            .map(|(&name, &(base, layout))| {
                let grid = if depth == 0 { base } else { layout };
                (name, assemble(grid, &tiles, size))
            })
            .collect();
        size *= scale;
    }

    // Start and end at cell centers, saving half a step on each side.
    assemble(recursive, &tiles, size)
        .into_iter()
        .filter(|(a, b, _)| a.0.abs_diff(b.0) == size)
        .map(|(_, _, steps)| steps - 1)
        .min()
        .unwrap()
}

fn part2(_: &str) -> &'static str {
    "Merry Christmas!"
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
