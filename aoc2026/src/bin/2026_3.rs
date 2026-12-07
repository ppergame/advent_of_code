use array2d::Array2D;

struct Map(Array2D<bool>);

impl Map {
    fn parse(s: &str) -> Self {
        let mut lines = vec![];
        for l in s.lines() {
            lines.push(
                l.chars()
                    .map(|c| match c {
                        '#' => true,
                        '.' => false,
                        _ => unreachable!(),
                    })
                    .collect::<Vec<_>>(),
            );
        }
        Self(Array2D::from_rows(&lines).unwrap())
    }

    fn is(&self, r: i64, c: i64) -> bool {
        if r < 0 || c < 0 {
            return false;
        }
        self.0.get(r as usize, c as usize).is_some_and(|b| *b)
    }

    fn num_rows(&self) -> i64 {
        self.0.num_rows() as i64
    }

    fn num_columns(&self) -> i64 {
        self.0.num_columns() as i64
    }
}

fn part1(inp: &str) -> i64 {
    let map = Map::parse(inp);
    let mut count = 0;
    for r in 0..map.num_rows() {
        for c in 0..map.num_columns() {
            if !map.is(r, c) {
                continue;
            }
            for c2 in c + 1..map.num_columns() {
                if !map.is(r, c2) {
                    continue;
                }
                let r2 = r + (c2 - c);
                if map.is(r2, c) && map.is(r2, c2) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part2(inp: &str) -> i64 {
    let map = Map::parse(inp);
    let mut count = 0;
    for or in 0..map.num_rows() {
        for oc in 0..map.num_columns() {
            if !map.is(or, oc) {
                continue;
            }
            for c2 in oc..map.num_columns() {
                for r2 in 0..or {
                    if c2 == oc && r2 == or {
                        continue;
                    }
                    let dr = r2 - or;
                    let dc = c2 - oc;

                    let r = or + dr;
                    let c = oc + dc;
                    if !map.is(r, c) {
                        continue;
                    }

                    let r = r + dc;
                    let c = c - dr;
                    if !map.is(r, c) {
                        continue;
                    }

                    let r = r - dr;
                    let c = c - dc;
                    if !map.is(r, c) {
                        continue;
                    }

                    let r = r - dc;
                    let c = c + dr;
                    assert!(r == or);
                    assert!(c == oc);

                    count += 1;
                }
            }
        }
    }
    count
}

xaoc::xaoc! {
    p1: [
        r"
#.###
.##.#
##.##
.#.#.
.##.#
" => 1,
    ],
    p2: [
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
#.###
.##.#
##.##
.#.#.
.##.#
" => 5,
    ]
}
