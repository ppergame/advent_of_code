fn count_squares(inp: &str, axis_aligned: bool) -> usize {
    let grid: Vec<_> = inp.lines().map(str::as_bytes).collect();
    let trees: Vec<_> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(x, &cell)| (cell == b'#').then_some((x, y)))
        })
        .collect();

    let mut count = 0;
    for (i, &(x, y)) in trees.iter().enumerate() {
        // Start at the top corner (top left for aligned squares) and take the right edge.
        for &(right_x, right_y) in &trees[i + 1..] {
            let dy = right_y - y;
            if (axis_aligned && dy != 0) || dy > x {
                break;
            }
            if right_x <= x {
                continue;
            }
            let dx = right_x - x;
            if right_y + dx < grid.len()
                && grid[y + dx][x - dy] == b'#'
                && grid[right_y + dx][right_x - dy] == b'#'
            {
                count += 1;
            }
        }
    }
    count
}

fn part1(inp: &str) -> usize {
    count_squares(inp, true)
}

fn part2(inp: &str) -> usize {
    count_squares(inp, false)
}

xaoc::xaoc! {
    p1: [
        r"
#...#
.....
.....
.....
#...#
" => 1,
        r"
.#..#
.....
.....
.#..#
.....
" => 1,
        r"
.....
.....
.##..
.##..
.....
" => 1,
        r"
#.###
.##.#
##.##
.#.#.
.##.#
" => 1,
        r"
#..#
.##.
.##.
#..#
" => 2,
        r"
#...#
.....
..#.#
.....
#.#.#
" => 2,
        r"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
" => 2,
        r"
.##..
.##.#
.....
#.##.
..##.
" => 2,
        r"
#.#.#
.....
#.#.#
.....
#.#.#
" => 5,
        r"
#####
#####
#####
#####
#####
" => 30,
    ],
    p2: [
        r"
#...#
.....
.....
.....
#...#
" => 1,
        r"
.#...
....#
.....
#....
...#.
" => 1,
        r"
..#..
.....
#...#
.....
..#..
" => 1,
        r"
....#..
.......
#......
.......
......#
.......
..#....
" => 1,
        r"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
" => 6,
        r"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
" => 6,
        r"
#.###
.##.#
##.##
.#.#.
.##.#
" => 5,
        r"
#######
#######
#######
#######
#######
#######
#######
" => 196,
    ],
}
