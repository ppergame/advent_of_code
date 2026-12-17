const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

const TRACES: [(u8, u8, usize); 6] = [
    (b'|', N | S, 2),
    (b'-', E | W, 3),
    (b'F', S | E, 5),
    (b'7', S | W, 7),
    (b'L', N | E, 11),
    (b'J', N | W, 13),
];

#[derive(Clone, Copy, Default, PartialEq)]
struct Tile {
    must: u8,
    may: u8,
}

fn neighbors(i: usize, stride: usize) -> [(usize, u8, u8); 4] {
    [
        (i - stride, N, S),
        (i + 1, E, W),
        (i + stride, S, N),
        (i - 1, W, E),
    ]
}

fn propagate(board: &mut [Tile], stride: usize) {
    loop {
        let mut changed = false;
        for i in 0..board.len() {
            let mut tile = board[i];
            if tile.must == tile.may {
                continue;
            }
            for (j, dir, back) in neighbors(i, stride) {
                if board[j].must & back != 0 {
                    tile.must |= dir;
                }
                if board[j].may & back == 0 {
                    tile.may &= !dir;
                }
            }
            if tile.must.count_ones() == 2 {
                tile.may = tile.must;
            } else if tile.may.count_ones() == 2 {
                tile.must = tile.may;
            }
            changed |= tile != board[i];
            board[i] = tile;
        }
        if !changed {
            return;
        }
    }
}

fn forbid_short_loops(board: &mut [Tile], stride: usize) -> bool {
    let mut changed = false;
    for start in 0..board.len() {
        if board[start].must.count_ones() != 1 {
            continue;
        }
        // Follow the forced path to its other end. Joining the ends now
        // would leave the remaining traces outside the circuit.
        let (mut prev, mut end) = (start, start);
        while let Some((next, _, _)) = neighbors(end, stride)
            .into_iter()
            .find(|&(j, dir, _)| j != prev && board[end].must & dir != 0)
        {
            (prev, end) = (end, next);
        }
        let undecided = board[start].may & !board[start].must;
        for (j, dir, back) in neighbors(start, stride) {
            if j == end && undecided & dir != 0 {
                board[start].may &= !dir;
                board[end].may &= !back;
                changed = true;
            }
        }
    }
    changed
}

fn solve(inp: &str, single_loop: bool) -> usize {
    // A border of obstructions makes every trace have four neighbors.
    let stride = inp.lines().next().unwrap().len() + 2;
    let mut board = vec![Tile::default(); stride * (inp.lines().count() + 2)];
    for (y, row) in inp.lines().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            board[(y + 1) * stride + x + 1] = match c {
                b'#' => Tile::default(),
                b'.' => Tile {
                    must: 0,
                    may: N | E | S | W,
                },
                _ => {
                    let &(_, mask, _) = TRACES.iter().find(|&&(ch, _, _)| ch == c).unwrap();
                    Tile {
                        must: mask,
                        may: mask,
                    }
                }
            };
        }
    }

    propagate(&mut board, stride);
    while single_loop && board.iter().any(|t| t.must != t.may) {
        assert!(forbid_short_loops(&mut board, stride), "deduction stalled");
        propagate(&mut board, stride);
    }

    board
        .iter()
        .enumerate()
        .filter_map(|(i, tile)| {
            let &(_, _, time) = TRACES.iter().find(|&&(_, mask, _)| mask == tile.must)?;
            Some(time * (i / stride + 1000 * (i % stride - 1)))
        })
        .sum()
}

fn part1(inp: &str) -> usize {
    solve(inp, false)
}

fn part2(inp: &str) -> usize {
    solve(inp, true)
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
