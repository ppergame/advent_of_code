use hashbrown::HashMap;
use sscanf::sscanf;
use z3::ast::Bool as ZBool;
use z3::ast::Real as ZReal;

#[derive(Debug, Copy, Clone)]
enum Def {
    At(i64, i64),
    From(i64, i64, usize),
    Between(usize, usize),
}

impl Def {
    fn parse(l: &str, intern: &mut Intern) -> (usize, Self) {
        if let Some((name, x, y)) = sscanf!(l, "{} is at {},{}", &str, i64, i64) {
            (intern.store(name), Def::At(x, y))
        } else if let Some((name, x, y, from)) =
            sscanf!(l, "{} is {},{} from {}", &str, i64, i64, &str)
        {
            (intern.store(name), Def::From(x, y, intern.store(from)))
        } else if let Some((name, one, two)) =
            sscanf!(l, "{} is between {} and {}", &str, &str, &str)
        {
            (
                intern.store(name),
                Def::Between(intern.store(one), intern.store(two)),
            )
        } else {
            unreachable!()
        }
    }
}

#[derive(Default)]
struct Intern {
    i: Vec<String>,
    m: HashMap<String, usize>,
}

impl Intern {
    fn store(&mut self, name: &str) -> usize {
        if let Some(&idx) = self.m.get(name) {
            return idx;
        }
        let idx = self.i.len();
        self.m.insert(name.to_string(), idx);
        self.i.push(name.to_string());
        idx
    }

    #[allow(dead_code)]
    fn get_s(&self, name: &str) -> usize {
        self.m[name]
    }

    #[allow(dead_code)]
    fn get(&self, idx: usize) -> &str {
        &self.i[idx]
    }
}

struct State {
    defs: Vec<(usize, Def)>,
    intern: Intern,
}

impl State {
    fn new(inp: &str) -> Self {
        let mut intern = Intern::default();

        let defs = inp
            .lines()
            .map(|l| Def::parse(l, &mut intern))
            .collect::<Vec<_>>();

        Self { defs, intern }
    }

    fn resolve(&self, t: &str) -> String {
        let solv = z3::Solver::new();
        let xvars = (0..self.intern.i.len())
            .map(|i| ZReal::new_const(format!("x_{i}")))
            .collect::<Vec<_>>();
        let yvars = (0..self.intern.i.len())
            .map(|i| ZReal::new_const(format!("y_{i}")))
            .collect::<Vec<_>>();
        for &(idx, def) in &self.defs {
            match def {
                Def::At(x, y) => {
                    solv.assert(xvars[idx].eq(ZReal::from_rational(x, 1)));
                    solv.assert(yvars[idx].eq(ZReal::from_rational(y, 1)));
                }
                Def::From(x, y, from) => {
                    solv.assert(
                        xvars[idx].eq(ZReal::add(&[&xvars[from], &ZReal::from_rational(x, 1)])),
                    );
                    solv.assert(
                        yvars[idx].eq(ZReal::add(&[&yvars[from], &ZReal::from_rational(y, 1)])),
                    );
                }
                Def::Between(one, two) => {
                    solv.assert(xvars[idx].eq(
                        ZReal::add(&[&xvars[one], &xvars[two]]).div(ZReal::from_rational(2, 1)),
                    ));
                    solv.assert(yvars[idx].eq(
                        ZReal::add(&[&yvars[one], &yvars[two]]).div(ZReal::from_rational(2, 1)),
                    ));
                }
            }
        }
        assert_eq!(solv.check(), z3::SatResult::Sat);
        let m = solv.get_model().unwrap();
        let idx = self.intern.get_s(t);
        let x = m.eval(&xvars[idx], true).unwrap().as_rational().unwrap();
        let y = m.eval(&yvars[idx], true).unwrap().as_rational().unwrap();

        solv.assert(ZBool::or(&[
            &xvars[idx].ne(ZReal::from_rational(x.0, x.1)),
            &yvars[idx].ne(ZReal::from_rational(y.0, y.1)),
        ]));
        assert_eq!(solv.check(), z3::SatResult::Unsat);

        assert_eq!(x.1, 1);
        assert_eq!(y.1, 1);
        format!("{},{}", x.0, y.0)
    }
}

fn part1(inp: &str) -> String {
    let state = State::new(inp);
    state.resolve("SHOVEL")
}

fn part2(inp: &str) -> String {
    let state = State::new(inp);
    state.resolve("X")
}

xaoc::xaoc! {
    p1: [
        r"
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
" => "10185,13797",
    ],
    p2: [],
}
