// Part 1: 24 mins, 6 secs
// Part 2: 1 hr, 8 min, 18 secs
use std::collections::{HashMap, HashSet};

use z3::{
    ast::{Ast, Real},
    Config, Context, Solver,
};

fn main() {
    let input: &str = include_str!("../data/07.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

#[derive(Clone, Copy, PartialEq)]
enum PosDesc {
    At(i32, i32),
    Relative(i32, i32, &'static str),
    Between(&'static str, &'static str),
}

fn get_relation(line: &'static str) -> (&'static str, PosDesc) {
    let name = line.split(" ").nth(0).unwrap();
    if line.contains("is at") {
        let (x, y) = line
            .split_once("is at ")
            .unwrap()
            .1
            .split_once(",")
            .unwrap();
        return (name, PosDesc::At(x.parse().unwrap(), y.parse().unwrap()));
    } else if line.contains("from") {
        let (x, y) = line
            .split_once(" is ")
            .unwrap()
            .1
            .split_once(" from")
            .unwrap()
            .0
            .split_once(",")
            .unwrap();

        return (
            name,
            PosDesc::Relative(
                x.parse().unwrap(),
                y.parse().unwrap(),
                line.split_once(" from ").unwrap().1,
            ),
        );
    } else if line.contains("between") {
        let (a, b) = line
            .split_once("between ")
            .unwrap()
            .1
            .split_once(" and ")
            .unwrap();
        return (name, PosDesc::Between(a, b));
    }
    panic!();
}

fn part1(input: &'static str) -> String {
    let mut instructions: HashMap<&'static str, PosDesc> = HashMap::new();
    for line in input.lines() {
        let (name, inst) = get_relation(line);
        instructions.insert(name, inst);
    }
    let mut stack: Vec<&'static str> = vec!["SHOVEL"];
    let mut coords: HashMap<&'static str, (i32, i32)> = HashMap::new();
    while stack.len() != 0 {
        let last = stack.last().unwrap();
        if coords.contains_key(last) {
            continue;
        }
        match instructions.get(last).unwrap() {
            PosDesc::At(x, y) => {
                coords.insert(last, (*x, *y));
                stack.pop();
            }
            PosDesc::Between(a, b) => {
                if coords.contains_key(a) && coords.contains_key(b) {
                    let a = coords.get(a).unwrap();
                    let b = coords.get(b).unwrap();
                    coords.insert(last, ((a.0 + b.0) / 2, (a.1 + b.1) / 2));
                    stack.pop();
                } else if !coords.contains_key(a) {
                    stack.push(a);
                } else if !coords.contains_key(b) {
                    stack.push(b);
                }
            }
            PosDesc::Relative(x, y, a) => {
                if !coords.contains_key(a) {
                    stack.push(a);
                } else {
                    let a = coords.get(a).unwrap();
                    coords.insert(last, (a.0 + x, a.1 + y));
                    stack.pop();
                }
            }
        };
    }
    let shovel = coords.get("SHOVEL").unwrap();
    format!("{},{}", shovel.0, shovel.1)
}

fn part2(input: &'static str) -> String {
    let mut instructions: Vec<(&'static str, PosDesc)> = Vec::new();
    let mut names: HashSet<&'static str> = HashSet::new();
    for line in input.lines() {
        let (name, inst) = get_relation(line);
        instructions.push((name, inst));
        names.insert(name);
        match inst {
            PosDesc::At(_, _) => (),
            PosDesc::Between(a, b) => {
                names.insert(a);
                names.insert(b);
            }
            PosDesc::Relative(_, _, a) => {
                names.insert(a);
            }
        }
    }
    let config = Config::new();
    let ctx = Context::new(&config);
    let solver = Solver::new(&ctx);
    let mut coords: HashMap<&'static str, (Real, Real)> = HashMap::new();

    for name in names.iter() {
        coords.insert(
            name,
            (
                Real::new_const(&ctx, format!("{name}_x")),
                Real::new_const(&ctx, format!("{name}_y")),
            ),
        );
    }
    let half = Real::from_real(&ctx, 1, 2);
    for (name, inst) in instructions.iter() {
        match inst {
            PosDesc::At(x, y) => {
                solver.assert(
                    &coords
                        .get(name)
                        .unwrap()
                        .0
                        ._eq(&Real::from_real(&ctx, *x, 1)),
                );
                solver.assert(
                    &coords
                        .get(name)
                        .unwrap()
                        .1
                        ._eq(&Real::from_real(&ctx, *y, 1)),
                );
            }
            PosDesc::Between(a, b) => {
                solver.assert(
                    &coords
                        .get(name)
                        .unwrap()
                        .0
                        ._eq(&(half.clone() * (coords[a].0.clone() + coords[b].0.clone()))),
                );
                solver.assert(
                    &coords
                        .get(name)
                        .unwrap()
                        .1
                        ._eq(&(half.clone() * (coords[a].1.clone() + coords[b].1.clone()))),
                );
            }
            PosDesc::Relative(x, y, a) => {
                solver.assert(
                    &coords[name]
                        .0
                        ._eq(&(coords[a].0.clone() + Real::from_real(&ctx, *x, 1))),
                );
                solver.assert(
                    &coords[name]
                        .1
                        ._eq(&(coords[a].1.clone() + Real::from_real(&ctx, *y, 1))),
                );
            }
        }
    }
    solver.check();
    let model = solver.get_model().unwrap();
    let val = model.eval(&coords["X"].0, false).unwrap();
    let (x_num, _x_denom) = val.as_real().unwrap();
    let val = model.eval(&coords["X"].1, false).unwrap();
    let (y_num, _y_denom) = val.as_real().unwrap();

    format!("{x_num},{y_num}")
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    assert_eq!(part1(input, "SHOVEL"), format!("10185,13797"));
}
