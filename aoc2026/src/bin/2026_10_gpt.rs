use std::collections::VecDeque;

use indexmap::IndexSet;
use itertools::Itertools;
use pathfinding::prelude::{astar, bfs_reach};

struct Maze {
    goal: usize,
    // step[state][direction] gives the next state. State 0 is always the start.
    step: Vec<[usize; 4]>,
}

// Each connected component has one robot and one shelter.
fn mazes(region: &str) -> impl Iterator<Item = Maze> {
    let stride = region.find('\n').unwrap() + 1;
    let tiles = region.as_bytes();
    let neighbors = move |i: usize| [i - stride, i + stride, i - 1, i + 1];

    region.match_indices('@').map(move |(start, _)| {
        let cells: IndexSet<_> = bfs_reach(start, |&i| {
            neighbors(i).into_iter().filter(|&j| tiles[j] != b'#')
        })
        .collect();
        Maze {
            goal: cells.iter().position(|&i| tiles[i] == b'S').unwrap(),
            step: cells
                .iter()
                .enumerate()
                .map(|(id, &i)| neighbors(i).map(|j| cells.get_index_of(&j).unwrap_or(id)))
                .collect(),
        }
    })
}

impl Maze {
    fn combine(self, other: Self) -> Self {
        let pair = |i, j| i * other.step.len() + j;
        let step = self
            .step
            .iter()
            .cartesian_product(&other.step)
            .map(|(a, b)| std::array::from_fn(|d| pair(a[d], b[d])))
            .collect();
        Self {
            goal: pair(self.goal, other.goal),
            step,
        }
    }

    fn distances(&self) -> Vec<usize> {
        let mut prev = vec![vec![]; self.step.len()];
        for (i, moves) in self.step.iter().enumerate() {
            for &j in moves {
                if i != j {
                    prev[j].push(i);
                }
            }
        }

        let mut dist = vec![usize::MAX; self.step.len()];
        dist[self.goal] = 0;
        let mut queue = VecDeque::from([self.goal]);
        while let Some(j) = queue.pop_front() {
            for &i in &prev[j] {
                if dist[i] == usize::MAX {
                    dist[i] = dist[j] + 1;
                    queue.push_back(i);
                }
            }
        }
        dist
    }
}

fn part1(inp: &str) -> usize {
    inp.split("\n\n")
        .map(|region| mazes(region).map(|m| m.distances()[0]).sum::<usize>())
        .product()
}

fn broadcasts(region: &str) -> usize {
    // Three groups keep the reverse BFS tables small even for 12 robots
    // (three tables of 17^4 entries).
    const GROUPS: usize = 3;
    let robots = mazes(region).collect_vec();
    let size = robots.len().div_ceil(GROUPS);
    let groups = robots
        .into_iter()
        .chunks(size)
        .into_iter()
        .map(|chunk| chunk.reduce(Maze::combine).unwrap())
        .collect_vec();
    let distances = groups.iter().map(Maze::distances).collect_vec();

    // Any successful broadcast must solve every group. The slowest
    // group's shortest path is therefore a lower bound on the work left.
    let remaining = |state: &[usize; GROUPS]| {
        distances
            .iter()
            .zip(state)
            .map(|(dist, &i)| dist[i])
            .max()
            .unwrap()
    };
    let successors = |&state: &[usize; GROUPS]| {
        [0, 1, 2, 3]
            .map(|d| {
                let mut next = state;
                for (i, group) in next.iter_mut().zip(&groups) {
                    *i = group.step[*i][d];
                }
                (next, 1)
            })
            .into_iter()
            .filter(|(next, _)| remaining(next) != usize::MAX)
    };
    astar(&[0; GROUPS], successors, remaining, |s| remaining(s) == 0)
        .unwrap()
        .1
}

fn part2(inp: &str) -> usize {
    inp.split("\n\n").map(broadcasts).product()
}

xaoc::xaoc! {
    p1: [r"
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
" => 48384],
    p2: [
        r"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
" => 21,
        r"
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################
" => 16,
        r"
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
" => 34,
    ],
}
