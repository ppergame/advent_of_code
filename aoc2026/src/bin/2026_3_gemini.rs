fn parse(inp: &str) -> (usize, usize, Vec<bool>, Vec<(isize, isize)>) {
    let lines: Vec<&[u8]> = inp.lines().map(str::as_bytes).collect();
    let h = lines.len();
    let w = lines[0].len();
    let mut grid = vec![false; h * w];
    let mut trees = Vec::new();
    for (r, row) in lines.iter().enumerate() {
        for (c, &b) in row.iter().enumerate() {
            if b == b'#' {
                grid[r * w + c] = true;
                trees.push((r as isize, c as isize));
            }
        }
    }
    (h, w, grid, trees)
}

fn part1(inp: &str) -> usize {
    let (h, w, grid, trees) = parse(inp);
    let mut count = 0;
    for &(r, c) in &trees {
        let (r, c) = (r as usize, c as usize);
        let max_s = (h - 1 - r).min(w - 1 - c);
        for s in 1..=max_s {
            if grid[r * w + (c + s)] && grid[(r + s) * w + c] && grid[(r + s) * w + (c + s)] {
                count += 1;
            }
        }
    }
    count
}

fn part2(inp: &str) -> usize {
    let (h, w, grid, trees) = parse(inp);
    let (hi, wi) = (h as isize, w as isize);
    let has = |r: isize, c: isize| -> bool {
        r >= 0 && r < hi && c >= 0 && c < wi && grid[r as usize * w + c as usize]
    };

    // Each square has a unique directed edge A -> B with dr > 0, dc >= 0
    // where the remaining two corners lie to the right: +(dc, -dr).
    let mut count = 0;
    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for &(r2, c2) in &trees[i + 1..] {
            let dr = r2 - r1;
            let dc = c2 - c1;
            if dr <= 0 || dc < 0 {
                continue;
            }
            if has(r1 + dc, c1 - dr) && has(r2 + dc, c2 - dr) {
                count += 1;
            }
        }
    }
    count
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
