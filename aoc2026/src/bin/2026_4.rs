fn ins(s: &str) -> usize {
    let cc = s.chars().collect::<Vec<_>>();
    'outer: for n in 1..cc.len() + 1 {
        for i in 0..n {
            let mut prev = '?';
            for chunk in 0..cc.len().div_ceil(n) {
                let next = *cc.get(chunk * n + i).unwrap_or(&'?');
                if prev != '?' && next != '?' && prev != next {
                    continue 'outer;
                }
                if next != '?' {
                    prev = next;
                }
            }
        }
        return n;
    }
    unreachable!("{s}")
}

fn part1(inp: &str) -> usize {
    inp.lines().map(ins).sum()
}

fn part2(inp: &str) -> usize {
    let inp = inp.replace('\n', "");
    ins(&inp)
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
    ],
}
