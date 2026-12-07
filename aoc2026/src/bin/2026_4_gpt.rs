fn shortest_period(barcode: &[u8]) -> usize {
    let known: Vec<_> = barcode
        .iter()
        .copied()
        .enumerate()
        .filter(|&(_, color)| color != b'?')
        .collect();
    let mut slots = vec![(0, 0); barcode.len()];

    for period in 1..=barcode.len() {
        let fits = known.iter().all(|&(index, color)| {
            let slot = &mut slots[index % period];
            // The period records which candidate last wrote this slot.
            if slot.0 == period && slot.1 != color {
                return false;
            }
            *slot = (period, color);
            true
        });
        if fits {
            return period;
        }
    }
    0
}

fn part1(inp: &str) -> usize {
    inp.lines()
        .map(|line| shortest_period(line.as_bytes()))
        .sum()
}

fn part2(inp: &str) -> usize {
    let barcode: Vec<_> = inp.lines().flat_map(str::bytes).collect();
    shortest_period(&barcode)
}

xaoc::xaoc! {
    p1: [
        r"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
" => 16,
        "rgbrgbrgbr" => 3,
        "?rv" => 2,
        "o??v???y" => 5,
        "??bg?v??" => 4,
        "??b?????" => 1,
        "???" => 1,
    ],
    p2: [
        r"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
" => 16,
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r" => 16,
    ],
}
