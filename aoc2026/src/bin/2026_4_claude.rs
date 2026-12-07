/// Does repeating some `p`-long instruction list reproduce every known color?
/// Each residue class mod `p` must agree on a single color.
fn fits(code: &[u8], p: usize) -> bool {
    let mut class = vec![b'?'; p];
    for (i, &c) in code.iter().enumerate() {
        let want = &mut class[i % p];
        if c == b'?' {
            continue;
        }
        if *want == b'?' {
            *want = c;
        } else if *want != c {
            return false;
        }
    }
    true
}

fn shortest(code: &[u8]) -> usize {
    (1..).find(|&p| fits(code, p)).unwrap()
}

fn part1(inp: &str) -> usize {
    inp.lines().map(|l| shortest(l.as_bytes())).sum()
}

fn part2(inp: &str) -> usize {
    let code: Vec<u8> = inp.bytes().filter(|&b| b != b'\n').collect();
    shortest(&code)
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
