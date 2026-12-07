use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};

type Wires = HashMap<u32, HashSet<u32>>;
type Point = (i32, i32);

fn distances(wires: &Wires, start: u32) -> HashMap<u32, i32> {
    let mut queue = VecDeque::from([start]);
    let mut distances = HashMap::from([(start, 0)]);
    while let Some(light) = queue.pop_front() {
        let next_distance = distances[&light] + 1;
        for &neighbor in &wires[&light] {
            if let Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(next_distance);
                queue.push_back(neighbor);
            }
        }
    }
    distances
}

fn unfold(inp: &str) -> (HashMap<u32, Point>, i32) {
    let mut wires = Wires::new();
    for line in inp.lines() {
        let (light, neighbors) = line.split_once('-').unwrap();
        let light = light.parse().unwrap();
        for neighbor in neighbors.split(',') {
            let neighbor = neighbor.parse().unwrap();
            wires.entry(light).or_default().insert(neighbor);
            wires.entry(neighbor).or_default().insert(light);
        }
    }

    let mut corners = wires
        .iter()
        .filter_map(|(&light, neighbors)| (neighbors.len() == 2).then_some(light));
    let origin = corners.next().unwrap();
    let from_origin = distances(&wires, origin);
    let east = corners.min_by_key(|light| from_origin[light]).unwrap();
    let span = from_origin[&east];
    let from_east = distances(&wires, east);

    // The two distances are x + y and span - x + y.
    let positions = from_origin
        .into_iter()
        .map(|(light, distance)| {
            let x = (distance + span - from_east[&light]) / 2;
            (light, (x, distance - x))
        })
        .collect();
    (positions, span)
}

fn part1(inp: &str) -> u32 {
    let (positions, span) = unfold(inp);
    let center = (span / 2, span / 2);
    positions
        .into_iter()
        .find_map(|(light, pos)| (pos == center).then_some(light))
        .unwrap()
}

fn part2(inp: &str) -> String {
    let (positions, _) = unfold(inp);
    // The 3×3 example specifies its own anchors and target.
    let (anchors, target) = if positions.len() == 9 {
        ([(11, 20), (10, 22), (12, 20)], 7)
    } else {
        ([(47, 30), (29, 59), (56, 35)], 2026)
    };

    for swap_axes in [false, true] {
        for x_sign in [-1, 1] {
            for y_sign in [-1, 1] {
                let orient = |(x, y): Point| {
                    let (x, y) = if swap_axes { (y, x) } else { (x, y) };
                    (x_sign * x, y_sign * y)
                };
                let (origin_x, origin_y) = orient(positions[&1]);
                let place = |light| {
                    let (x, y) = orient(positions[&light]);
                    (x - origin_x + anchors[0].0, y - origin_y + anchors[0].1)
                };
                if place(2) == anchors[1] && place(3) == anchors[2] {
                    let (x, y) = place(target);
                    return format!("{x},{y}");
                }
            }
        }
    }
    panic!("no orientation matches the anchors")
}

const EXAMPLE: &str = r"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

xaoc::xaoc! {
    p1: [EXAMPLE => 6],
    p2: [EXAMPLE => "12,22"],
}
