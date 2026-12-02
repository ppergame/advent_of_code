use hashbrown::HashMap;

const WP: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];
const L: usize = WP.len();

fn make_next() -> HashMap<(char, char), usize> {
    let mut next = HashMap::new();
    for i in 0..L {
        for ii in 1..1 + L {
            let c = WP[(i + ii) % L];
            next.insert((WP[i], c), ii);
        }
    }
    next
}

fn part1(inp: &str) -> usize {
    let next = make_next();
    let mut wp = 'r';
    let mut steps = 0;
    for c in inp.trim().chars() {
        steps += next[&(wp, c)];
        wp = c;
    }
    steps
}

fn part2(inp: &str) -> usize {
    let next = make_next();
    let mut m = HashMap::<char, usize>::new();
    for c in inp.chars() {
        *m.entry(c).or_default() += 1;
    }
    let mut wp = 'r';
    let mut steps = 0;
    while let Some((s, k, v)) = m
        .iter_mut()
        .filter_map(|(k, v)| {
            if *v == 0 {
                None
            } else {
                Some((next[&(wp, *k)], *k, v))
            }
        })
        .max()
    {
        *v -= 1;
        steps += s;
        wp = k;
    }
    steps
}

xaoc::xaoc!(sample = "obbvb", sample2 = "roygbvroygbvroygbv");
