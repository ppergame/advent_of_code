use array2d::Array2D;
use colored::Colorize;
use hashbrown::HashSet;
use indexmap::IndexSet;
use std::collections::VecDeque;
use tinyvec::{ArrayVec, array_vec};

#[derive(Clone)]
struct Board {
    a: Array2D<Cell>,
    walls: usize,
}

impl Board {
    #[allow(dead_code)]
    fn print(&self) {
        for r in 0..self.a.num_rows() {
            for c in 0..self.a.num_columns() {
                eprint!("{}", self.get(r, c));
            }
            eprintln!();
        }
    }

    #[allow(dead_code)]
    fn pprint(&self, path: &IndexSet<(usize, usize)>) {
        for r in 0..self.a.num_rows() {
            for c in 0..self.a.num_columns() {
                let mut s = format!("{}", self.get(r, c));
                if path.contains(&(r, c)) || s == "#" {
                    s = s.red().to_string();
                }
                eprint!("{s}");
            }
            eprintln!();
        }
    }

    fn parse(s: &str) -> Self {
        let cols = s.lines().next().unwrap().chars().count();
        let rows = s.lines().count();
        let mut ret = Self {
            a: Array2D::filled_with(Cell::Dmg, rows, cols),
            walls: 0,
        };
        for (row, l) in s.lines().enumerate() {
            for (col, c) in l.chars().enumerate() {
                if c == '#' {
                    ret.a[(row, col)] = Cell::Obs;
                    ret.walls += 1;
                    continue;
                }
            }
        }
        for (row, l) in s.lines().enumerate() {
            for (col, c) in l.chars().enumerate() {
                if ret.get(row, col) == Cell::Dmg {
                    match Cell::parse(c) {
                        Cell::Dmg => {
                            let cc = ret.candidates(row, col);
                            if cc.len() == 1 {
                                assert!(ret.set(row, col, cc[0]));
                            }
                        }
                        cc => {
                            assert!(ret.set(row, col, cc));
                        }
                    }
                }
            }
        }
        ret
    }

    fn candidates(&self, r: usize, c: usize) -> ArrayVec<[Cell; 6]> {
        let cc = self.get(r, c);
        assert_ne!(cc, Cell::Obs);
        if cc != Cell::Dmg {
            return ArrayVec::from_iter([cc]);
        }
        let up = if r == 0 {
            Cell::Obs
        } else {
            self.get(r - 1, c)
        };
        let down = if r >= self.a.num_rows() - 1 {
            Cell::Obs
        } else {
            self.get(r + 1, c)
        };
        let left = if c == 0 {
            Cell::Obs
        } else {
            self.get(r, c - 1)
        };
        let right = if c >= self.a.num_columns() - 1 {
            Cell::Obs
        } else {
            self.get(r, c + 1)
        };
        Cell::candidates()
            .into_iter()
            .filter(|cell| {
                cell.conn(Dir::Up).compat(up.conn(Dir::Down))
                    && cell.conn(Dir::Down).compat(down.conn(Dir::Up))
                    && cell.conn(Dir::Left).compat(left.conn(Dir::Right))
                    && cell.conn(Dir::Right).compat(right.conn(Dir::Left))
            })
            .collect()
    }

    fn pathfill(&self) -> usize {
        let mut path = IndexSet::new();
        path.extend([(0, 0)]);
        self.do_pathfill(path).unwrap()
    }

    fn do_pathfill(&self, path: IndexSet<(usize, usize)>) -> Option<usize> {
        let mut path = path.clone();
        let mut next = self.clone();
        let mut candidates = array_vec!();
        let (mut nr, mut nc);
        loop {
            let (r, c) = *path.last().unwrap();
            let adj = self.adj(r, c);
            (nr, nc) = if path.len() > 1 && adj[1] == path[path.len() - 2] {
                adj[0]
            } else {
                adj[1]
            };
            candidates = self.candidates(nr, nc);
            if candidates.len() != 1 {
                break;
            }
            if (nr, nc) == *path.first().unwrap()
                && path.len() + self.walls == self.a.num_elements()
            {
                return Some(self.cost());
            }
            if !path.insert((nr, nc)) {
                return None;
            }
            next.set(nr, nc, candidates[0]);
        }
        if path.len() > 1
            && self.reachable_except(nr, nc, *path.first().unwrap(), *path.last().unwrap()) - 2
                + self.walls
                + path.len()
                < self.a.num_elements()
        {
            return None;
        }
        for cc in candidates {
            let mut path = path.clone();
            path.insert((nr, nc));
            let mut next = next.clone();
            if next.set(nr, nc, cc)
                && let Some(ret) = next.do_pathfill(path)
            {
                return Some(ret);
            }
        }
        None
    }

    fn adj(&self, r: usize, c: usize) -> ArrayVec<[(usize, usize); 4]> {
        let cc = self.get(r, c);
        assert_ne!(cc, Cell::Obs);
        let mut ret = ArrayVec::<[(usize, usize); 4]>::new();
        if r > 0 {
            let up = (r - 1, c);
            if cc.conn(Dir::Up).connectable(self.a[up].conn(Dir::Down)) {
                ret.push(up);
            }
        }
        if r < self.a.num_rows() - 1 {
            let down = (r + 1, c);
            if cc.conn(Dir::Down).connectable(self.a[down].conn(Dir::Up)) {
                ret.push(down);
            }
        }
        if c > 0 {
            let left = (r, c - 1);
            if cc
                .conn(Dir::Left)
                .connectable(self.a[left].conn(Dir::Right))
            {
                ret.push(left);
            }
        }
        if c < self.a.num_columns() - 1 {
            let right = (r, c + 1);
            if cc
                .conn(Dir::Right)
                .connectable(self.a[right].conn(Dir::Left))
            {
                ret.push(right);
            }
        }
        ret
    }

    fn neighbors(&self, r: usize, c: usize) -> ArrayVec<[(usize, usize); 4]> {
        let mut ret = array_vec!();
        if r > 0 {
            ret.push((r - 1, c));
        }
        if r < self.a.num_rows() - 1 {
            ret.push((r + 1, c));
        }
        if c > 0 {
            ret.push((r, c - 1));
        }
        if c < self.a.num_columns() - 1 {
            ret.push((r, c + 1));
        }
        ret
    }

    fn cost(&self) -> usize {
        let mut ret = 0;
        for r in 0..self.a.num_rows() {
            for c in 0..self.a.num_columns() {
                let score = match self.get(r, c) {
                    Cell::Obs => 0,
                    Cell::Dmg => 0,
                    Cell::Vert => 2,
                    Cell::Horiz => 3,
                    Cell::DownRight => 5,
                    Cell::DownLeft => 7,
                    Cell::UpRight => 11,
                    Cell::UpLeft => 13,
                };
                ret += score * (1 + r + c * 1000);
            }
        }
        ret
    }

    fn reachable_except(
        &self,
        r: usize,
        c: usize,
        p1: (usize, usize),
        p2: (usize, usize),
    ) -> usize {
        let mut todo = VecDeque::from([(r, c)]);
        let mut seen = HashSet::<(usize, usize)>::from([p1, p2]);
        while let Some((r, c)) = todo.pop_front() {
            if seen.contains(&(r, c)) {
                continue;
            }
            seen.insert((r, c));
            todo.extend(self.adj(r, c));
        }
        seen.len()
    }

    fn set(&mut self, r: usize, c: usize, cc: Cell) -> bool {
        assert_ne!(cc, Cell::Obs);
        assert_ne!(cc, Cell::Dmg);

        if self.get(r, c) == cc {
            return true;
        }

        self.a[(r, c)] = cc;
        let mut todo = VecDeque::from_iter(self.neighbors(r, c));
        while let Some((r, c)) = todo.pop_front() {
            if self.get(r, c) != Cell::Dmg {
                continue;
            }
            let cc = self.candidates(r, c);
            if cc.is_empty() {
                return false;
            }
            if cc.len() > 1 {
                continue;
            }
            self.a[(r, c)] = cc[0];
            for (nr, nc) in self.neighbors(r, c) {
                if self.get(nr, nc) != Cell::Dmg {
                    continue;
                }
                todo.push_back((nr, nc));
            }
        }
        true
    }

    fn get(&self, r: usize, c: usize) -> Cell {
        self.a[(r, c)]
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    #[allow(dead_code)]
    fn apply(self, r: usize, c: usize) -> (usize, usize) {
        match self {
            Dir::Up => (r - 1, c),
            Dir::Down => (r + 1, c),
            Dir::Left => (r, c - 1),
            Dir::Right => (r, c + 1),
        }
    }

    #[allow(dead_code)]
    fn rev(self) -> Self {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Conn {
    Yes,
    No,
    Maybe,
}

impl Conn {
    fn compat(self, other: Self) -> bool {
        match self {
            Conn::Yes => other == Conn::Yes || other == Conn::Maybe,
            Conn::No => other == Conn::No || other == Conn::Maybe,
            Conn::Maybe => true,
        }
    }

    fn connectable(self, other: Self) -> bool {
        match self {
            Conn::Yes | Conn::Maybe => other == Conn::Yes || other == Conn::Maybe,
            Conn::No => false,
        }
    }
}

#[derive(Default, Debug, Copy, Clone, Eq, PartialEq, Hash)]
enum Cell {
    #[default]
    Obs,
    Dmg,
    Vert,
    Horiz,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Cell {
    fn parse(c: char) -> Self {
        match c {
            '#' => Cell::Obs,
            '.' => Cell::Dmg,
            '|' => Cell::Vert,
            '-' => Cell::Horiz,
            'F' => Cell::DownRight,
            '7' => Cell::DownLeft,
            'L' => Cell::UpRight,
            'J' => Cell::UpLeft,
            _ => unreachable!(),
        }
    }

    fn candidates() -> [Self; 6] {
        [
            Cell::Vert,
            Cell::Horiz,
            Cell::DownRight,
            Cell::DownLeft,
            Cell::UpRight,
            Cell::UpLeft,
        ]
    }

    fn conn(self, dir: Dir) -> Conn {
        if self == Cell::Obs {
            return Conn::No;
        }
        if self == Cell::Dmg {
            return Conn::Maybe;
        }
        let (dir1, dir2) = self.dirs().unwrap();
        if dir == dir1 || dir == dir2 {
            Conn::Yes
        } else {
            Conn::No
        }
    }

    // fn between(dir1: Dir, dir2: Dir) -> Self {
    //     assert_ne!(dir1, dir2);
    //     match (dir1, dir2) {
    //         (Dir::Up, Dir::Down) => Cell::Vert,
    //         (Dir::Left, Dir::Right) => Cell::Horiz,
    //         (Dir::Down, Dir::Right) => Cell::DownRight,
    //         (Dir::Down, Dir::Left) => Cell::DownLeft,
    //         (Dir::Up, Dir::Right) => Cell::UpRight,
    //         (Dir::Up, Dir::Left) => Cell::UpLeft,
    //         _ => Self::between(dir2, dir1),
    //     }
    // }

    fn dirs(self) -> Option<(Dir, Dir)> {
        if self == Cell::Obs || self == Cell::Dmg {
            return None;
        }
        Some(match self {
            Cell::Vert => (Dir::Up, Dir::Down),
            Cell::Horiz => (Dir::Left, Dir::Right),
            Cell::DownRight => (Dir::Down, Dir::Right),
            Cell::DownLeft => (Dir::Down, Dir::Left),
            Cell::UpRight => (Dir::Up, Dir::Right),
            Cell::UpLeft => (Dir::Up, Dir::Left),
            _ => unreachable!(),
        })
    }
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Cell::Obs => '#',
            Cell::Dmg => '.',
            Cell::Vert => '|',
            Cell::Horiz => '-',
            Cell::DownRight => 'F',
            Cell::DownLeft => '7',
            Cell::UpRight => 'L',
            Cell::UpLeft => 'J',
        };
        write!(f, "{c}")
    }
}

fn part1(inp: &str) -> usize {
    let board = Board::parse(inp);
    board.cost()
}

fn part2(inp: &str) -> usize {
    let board = Board::parse(inp);
    board.pathfill()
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
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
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
