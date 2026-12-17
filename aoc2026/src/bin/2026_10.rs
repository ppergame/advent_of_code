use hashbrown::{HashMap, HashSet};
use tinyvec::ArrayVec;

struct Maze {
    map: HashSet<(i64, i64)>,
    bots: Vec<(i64, i64)>,
    shelters: HashSet<(i64, i64)>,
    heuristic: HashMap<(i64, i64), i64>,
    max_r: i64,
    max_c: i64,
}

impl Maze {
    fn parse(s: &str) -> Vec<Self> {
        s.split("\n\n")
            .map(|s| {
                let mut map = HashSet::new();
                let mut bots = vec![];
                let mut shelters = HashSet::new();
                let mut max_r = 0;
                let mut max_c = 0;
                for (r, l) in s.lines().enumerate() {
                    for (c, char) in l.chars().enumerate() {
                        let r = r as i64;
                        let c = c as i64;
                        max_r = max_r.max(r);
                        max_c = max_c.max(c);
                        match char {
                            '#' => (),
                            '.' => {
                                map.insert((r, c));
                            }
                            '@' => {
                                bots.push((r, c));
                                map.insert((r, c));
                            }
                            'S' => {
                                shelters.insert((r, c));
                                map.insert((r, c));
                            }
                            _ => unreachable!(),
                        }
                    }
                }
                let mut ret = Self {
                    map,
                    bots,
                    shelters,
                    heuristic: HashMap::new(),
                    max_r,
                    max_c,
                };
                ret.build_heuristic();
                ret
            })
            .collect()
    }

    fn build_heuristic(&mut self) {
        let mut heuristic = HashMap::new();
        for s in &self.shelters {
            for r in pathfinding::directed::dijkstra::dijkstra_reach(s, |p| self.succ(*p)) {
                heuristic.insert(r.node, r.total_cost);
            }
        }
        self.heuristic = heuristic;
    }

    #[allow(dead_code)]
    fn print(&self, b: &[(i64, i64)]) {
        let b = b.iter().collect::<HashSet<_>>();
        for r in 0..=self.max_r {
            for c in 0..=self.max_c {
                if b.contains(&&(r, c)) {
                    eprint!("@");
                } else if self.shelters.contains(&(r, c)) {
                    eprint!("S");
                } else if self.map.contains(&(r, c)) {
                    eprint!(".");
                } else {
                    eprint!("#");
                }
            }
            eprintln!();
        }
    }

    fn succ(&self, (r, c): (i64, i64)) -> ArrayVec<[((i64, i64), i64); 4]> {
        [(r + 1, c), (r, c + 1), (r - 1, c), (r, c - 1)]
            .into_iter()
            .filter(|p| self.map.contains(p))
            .map(|p| (p, 1))
            .collect()
        //
    }

    fn bro(&self, (r, c): (i64, i64), (dr, dc): (i64, i64)) -> (i64, i64) {
        let (nr, nc) = (r + dr, c + dc);
        if self.map.contains(&(nr, nc)) {
            (nr, nc)
        } else {
            (r, c)
        }
    }
}

fn part1(inp: &str) -> i64 {
    let mm = Maze::parse(inp);
    mm.into_iter()
        .map(|m| {
            m.bots
                .iter()
                .map(|b| {
                    pathfinding::directed::astar::astar(
                        b,
                        |p| m.succ(*p),
                        |p| m.heuristic[p],
                        |p| m.shelters.contains(p),
                    )
                    .unwrap()
                    .1
                })
                .sum::<i64>()
        })
        .product()
}

fn part2(inp: &str) -> i64 {
    let mm = Maze::parse(inp);
    mm.into_iter()
        .map(|m| {
            pathfinding::directed::astar::astar(
                &m.bots.clone(),
                |v| {
                    [(-1, 0), (1, 0), (0, -1), (0, 1)]
                        .into_iter()
                        .filter_map(|d| {
                            let nv = v.iter().map(|p| m.bro(*p, d)).collect::<Vec<_>>();
                            if &nv == v { None } else { Some((nv, 1)) }
                        })
                        .collect::<ArrayVec<[_; 4]>>()
                },
                |v| v.iter().map(|p| m.heuristic[p]).max().unwrap(),
                |v| v.iter().all(|p| m.shelters.contains(p)),
            )
            .unwrap()
            .1
        })
        .product()
}

xaoc::xaoc! {
    p1: [
        r"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
" => 48384,
    ],
    p2: [
        r"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
" => 11424,
    ],
}
