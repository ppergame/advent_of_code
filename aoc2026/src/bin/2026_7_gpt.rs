use num::{BigRational, One, Zero};
use std::collections::{BTreeMap, HashMap};

type Point = [BigRational; 2];

struct Equation<'a> {
    terms: BTreeMap<&'a str, BigRational>,
    rhs: Point,
}

impl<'a> Equation<'a> {
    fn location(name: &'a str) -> Self {
        Self {
            terms: BTreeMap::from([(name, BigRational::one())]),
            rhs: [BigRational::zero(), BigRational::zero()],
        }
    }

    fn parse(line: &'a str) -> Self {
        let (name, description) = line.split_once(" is ").unwrap();
        let mut equation = Self::location(name);
        if let Some(pair) = description.strip_prefix("at ") {
            equation.rhs = coordinate_pair(pair);
        } else if let Some(between) = description.strip_prefix("between ") {
            let (a, b) = between.split_once(" and ").unwrap();
            let negative_half = BigRational::new((-1).into(), 2.into());
            equation.add_term(a, negative_half.clone());
            equation.add_term(b, negative_half);
        } else {
            let (offset, base) = description.split_once(" from ").unwrap();
            equation.add_term(base, -BigRational::one());
            equation.rhs = coordinate_pair(offset);
        }
        equation
    }

    fn add_term(&mut self, name: &'a str, coefficient: BigRational) {
        let term = self.terms.entry(name).or_default();
        *term += coefficient;
        if term.is_zero() {
            self.terms.remove(name);
        }
    }

    fn reduce(&mut self, pivots: &HashMap<&'a str, Self>) {
        while let Some((&name, coefficient)) = self.terms.first_key_value() {
            let Some(pivot) = pivots.get(name) else {
                break;
            };
            let scale = coefficient / &pivot.terms[name];
            for (&location, term) in &pivot.terms {
                self.add_term(location, -(term * &scale));
            }
            for (value, offset) in self.rhs.iter_mut().zip(&pivot.rhs) {
                *value -= offset * &scale;
            }
        }
    }
}

fn coordinate_pair(pair: &str) -> Point {
    let (x, y) = pair.split_once(',').unwrap();
    [x, y].map(|coordinate| BigRational::from_integer(coordinate.parse().unwrap()))
}

fn coordinates(inp: &str, target: &str) -> String {
    let mut pivots = HashMap::new();
    for mut equation in inp.lines().map(Equation::parse) {
        equation.reduce(&pivots);
        if let Some((&name, _)) = equation.terms.first_key_value() {
            pivots.insert(name, equation);
        } else {
            assert!(equation.rhs.iter().all(Zero::is_zero));
        }
    }

    // Reducing target = 0 leaves 0 = -target when its coordinates are determined.
    let mut equation = Equation::location(target);
    equation.reduce(&pivots);
    assert!(
        equation.terms.is_empty(),
        "location {target} is undetermined"
    );
    let [x, y] = equation.rhs.map(|coordinate| -coordinate);
    format!("{x},{y}")
}

fn part1(inp: &str) -> String {
    coordinates(inp, "SHOVEL")
}

fn part2(inp: &str) -> String {
    coordinates(inp, "X")
}

xaoc::xaoc! {
    p1: [r"
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
" => "10185,13797"],
    p2: [],
}
