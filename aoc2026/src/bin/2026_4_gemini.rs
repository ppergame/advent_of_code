fn min_period(s: &[u8]) -> usize {
    let n = s.len();
    'period: for p in 1..=n {
        for r in 0..p {
            let mut color = b'?';
            let mut i = r;
            while i < n {
                let c = s[i];
                if c != b'?' {
                    if color == b'?' {
                        color = c;
                    } else if color != c {
                        continue 'period;
                    }
                }
                i += p;
            }
        }
        return p;
    }
    n
}

fn part1(inp: &str) -> usize {
    inp.lines().map(|l| min_period(l.as_bytes())).sum()
}

fn part2(inp: &str) -> usize {
    let joined: Vec<u8> = inp.bytes().filter(|&b| b != b'\n' && b != b'\r').collect();
    min_period(&joined)
}

xaoc::xaoc! {
    p1: [r"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
" => 16],
    p2: [r"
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
" => 16],
}
