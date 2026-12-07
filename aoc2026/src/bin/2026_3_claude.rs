use std::collections::HashSet;

type P = (i64, i64);

fn trees(inp: &str) -> Vec<P> {
    let mut out = vec![];
    for (y, row) in inp.lines().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                out.push((x as i64, y as i64));
            }
        }
    }
    out
}

/// Every square has exactly one counter-clockwise edge `p -> p + v` with
/// v.0 > 0 and v.1 >= 0; count squares by that edge. `aligned` restricts
/// to v.1 == 0.
fn count(inp: &str, aligned: bool) -> usize {
    let trees = trees(inp);
    let set: HashSet<P> = trees.iter().copied().collect();
    let mut n = 0;
    for &p in &trees {
        for &q in &trees {
            let v = (q.0 - p.0, q.1 - p.1);
            if v.0 <= 0 || v.1 < 0 || (aligned && v.1 != 0) {
                continue;
            }
            let r = (-v.1, v.0);
            if set.contains(&(q.0 + r.0, q.1 + r.1)) && set.contains(&(p.0 + r.0, p.1 + r.1)) {
                n += 1;
            }
        }
    }
    n
}

fn part1(inp: &str) -> usize {
    count(inp, true)
}

fn part2(inp: &str) -> usize {
    count(inp, false)
}

xaoc::xaoc! {
    p1: [r"
#...#
.....
.....
.....
#...#
" => 1, r"
#.###
.##.#
##.##
.#.#.
.##.#
" => 1, r"
#..#
.##.
.##.
#..#
" => 2, r"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
" => 2, r"
.##..
.##.#
.....
#.##.
..##.
" => 2, r"
#.#.#
.....
#.#.#
.....
#.#.#
" => 5, r"
#####
#####
#####
#####
#####
" => 30],
    p2: [r"
.#...
....#
.....
#....
...#.
" => 1, r"
....#..
.......
#......
.......
......#
.......
..#....
" => 1, r"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
" => 6, r"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
" => 6, r"
#.###
.##.#
##.##
.#.#.
.##.#
" => 5, r"
#######
#######
#######
#######
#######
#######
#######
" => 196],
}
