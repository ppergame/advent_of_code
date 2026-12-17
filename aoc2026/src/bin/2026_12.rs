use array2d::Array2D;
use hashbrown::{HashMap, HashSet};
use itertools::Itertools as _;
use sscanf::sscanf;
use tinyvec::ArrayVec;

#[derive(Debug)]
struct Room {
    map: HashSet<(i64, i64)>,
    cmap: Array2D<char>,
}

impl Room {
    fn parse(inp: &str) -> HashMap<char, Room> {
        let mut ret = HashMap::new();
        for block in inp.split("\n\n\n") {
            let mut sp = block.split("\n\n");
            let id = sscanf!(sp.next().unwrap(), "Room \"{}\":", char).unwrap();
            let cmap = Array2D::from_rows(
                &sp.next()
                    .unwrap()
                    .lines()
                    .map(|l| l.chars().collect::<Vec<_>>())
                    .collect::<Vec<_>>(),
            )
            .unwrap();
            let mut map = HashSet::new();
            for (r, l) in sp.next().unwrap().lines().enumerate() {
                for (c, ch) in l.chars().enumerate() {
                    if ch == '.' {
                        map.insert((r as i64, c as i64));
                    }
                }
            }
            ret.insert(id, Room { map, cmap });
        }
        ret
    }

    fn succ(&self, (r, c): (i64, i64)) -> ArrayVec<[((i64, i64), usize); 4]> {
        [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)]
            .into_iter()
            .filter_map(|p| self.map.contains(&p).then_some((p, 1)))
            .collect()
    }

    fn mdist(&self, from: (i64, i64), (tr, tc): (i64, i64)) -> Option<usize> {
        pathfinding::directed::dijkstra::dijkstra(&from, |p| self.succ(*p), |p| *p == (tr, tc))
            .map(|(_, cost)| cost)
    }
}

type Graph = HashMap<(i64, i64), HashMap<(i64, i64), usize>>;

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
struct Layer {
    id: char,
    remain: usize,
}

impl Layer {
    fn new(id: char, remain: usize) -> Self {
        Self { id, remain }
    }
}

fn grad(graph: &mut Graph, a: (i64, i64), b: (i64, i64), cost: usize) {
    graph.entry(a).or_default().insert(b, cost);
    graph.entry(b).or_default().insert(a, cost);
}

#[derive(Default)]
struct Paths {
    graphs: HashMap<Layer, Graph>,
    len: i64,
}

impl Paths {
    fn fill(&mut self, layer: Layer, rooms: &HashMap<char, Room>) {
        if self.graphs.contains_key(&layer) {
            return;
        }
        // eprintln!("{layer:?}");
        let len = self.len;
        if layer.remain == 0 {
            let mid = len / 2;
            let mut graph = Graph::new();
            for [a, b] in [(mid, 0), (0, mid), (mid, len - 1), (len - 1, mid)]
                .into_iter()
                .array_combinations()
            {
                if let Some(cost) = rooms[&layer.id].mdist(a, b) {
                    grad(&mut graph, a, b, cost);
                }
            }
            // eprintln!("{graph:?}");
            self.graphs.insert(layer, graph);
            return;
        }
        let room = &rooms[&layer.id];
        let mut combi = Graph::new();
        let size = len.pow(layer.remain as u32);
        for r in 0..len {
            for c in 0..len {
                let ch = room.cmap[(r as usize, c as usize)];
                let nlayer = Layer::new(ch, layer.remain - 1);
                self.fill(nlayer, rooms);
                let rs = r * size;
                let cs = c * size;
                for (&a, edges) in &self.graphs[&nlayer] {
                    let (ar, ac) = a;
                    if ar == size - 1 && r != len - 1 {
                        grad(
                            &mut combi,
                            self.bamp(rs, cs, a),
                            self.bamp(rs, cs, (ar + 1, ac)),
                            1,
                        );
                    }
                    if ac == size - 1 && c != len - 1 {
                        grad(
                            &mut combi,
                            self.bamp(rs, cs, a),
                            self.bamp(rs, cs, (ar, ac + 1)),
                            1,
                        );
                    }
                    for (&b, &cost) in edges {
                        if a >= b {
                            continue;
                        }
                        grad(&mut combi, self.bamp(rs, cs, a), self.bamp(rs, cs, b), cost);
                    }
                }
            }
        }
        // eprintln!("combi {}", combi.len());
        let perim = combi
            .keys()
            .copied()
            .filter(|(r, c)| *r == 0 || *c == 0 || *r == size * len - 1 || *c == size * len - 1)
            .collect::<HashSet<_>>();
        // eprintln!("perim {}", perim.len());
        let mut graph = Graph::new();
        for a in &perim {
            for b in &perim {
                if a >= b {
                    continue;
                }
                if let Some((_, cost)) =
                    pathfinding::directed::dijkstra::dijkstra(a, |p| combi[p].clone(), |p| p == b)
                {
                    grad(&mut graph, *a, *b, cost);
                }
            }
        }
        // eprintln!("{}", graph.len());
        self.graphs.insert(layer, graph);
    }

    fn bamp(&self, r: i64, c: i64, (pr, pc): (i64, i64)) -> (i64, i64) {
        (pr + r, pc + c)
    }
}

fn part1(inp: &str) -> usize {
    const ROUNDS: usize = 9;
    let rooms = Room::parse(inp);
    let len = rooms[&'T'].cmap.num_rows() as i64;
    let mut finder = Paths {
        graphs: Default::default(),
        len,
    };
    let layer = Layer::new('T', 9);
    finder.fill(layer, &rooms);
    *finder.graphs[&layer]
        .iter()
        .filter_map(|((_, c), edges)| {
            if *c != 0 {
                return None;
            }
            edges
                .iter()
                .filter_map(|((_, ec), cost)| {
                    if *ec == len.pow(ROUNDS as u32 + 1) - 1 {
                        Some(cost)
                    } else {
                        None
                    }
                })
                .min()
        })
        .min()
        .unwrap()
}

fn part2(_inp: &str) -> i64 {
    0
}

xaoc::xaoc! {
    p1: [
        r#"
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
"# => 19472200,
    ],
}
