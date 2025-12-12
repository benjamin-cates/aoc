// Started at 10:09:30

use z3::{ast::Int, SatResult};

fn main() {
    let input: &str = include_str!("../data/12.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
}

fn flip_omino(mut omino: Vec<bool>) -> Vec<bool> {
    omino.swap(0, 2);
    omino.swap(3, 5);
    omino.swap(6, 8);
    omino
}
fn rotate_omino_90(mut omino: Vec<bool>) -> Vec<bool> {
    omino.swap(0, 2);
    omino.swap(0, 8);
    omino.swap(0, 6);
    omino.swap(1, 5);
    omino.swap(1, 7);
    omino.swap(1, 3);
    omino
}

fn process_ominoes(ominoes: &Vec<Vec<bool>>) -> (Vec<Vec<bool>>, Vec<usize>) {
    let mut id_list = vec![];
    let mut out_ominoes = vec![];
    for (id, omino) in ominoes.iter().enumerate() {
        for rotation in 0..4 {
            for flip in 0..1 {
                let mut new_omino = omino.clone();
                if flip == 1 {
                    new_omino = flip_omino(new_omino);
                }
                for _ in 0..rotation {
                    new_omino = rotate_omino_90(new_omino);
                }
                if !out_ominoes.contains(&new_omino) {
                    out_ominoes.push(new_omino);
                    id_list.push(id);
                }
            }
        }
    }
    (out_ominoes, id_list)
}

fn can_fit(
    ominoes: &[&[bool]],
    ids: &[usize],
    width: usize,
    height: usize,
    quantities: Vec<usize>,
) -> bool {
    ////let solver = z3::Solver::new();

    //let mut variables: Vec<Vec<Vec<Int>>> = vec![];
    //for y in 0..(height - 2) {
    //    variables.push(vec![]);
    //    for x in 0..(width - 2) {
    //        variables[y].push(vec![]);
    //        for id in 0..ominoes.len() {
    //            variables[y][x].push(Int::new_const(
    //                ((y * width + x) * ominoes.len() + id) as u32,
    //            ));
    //            solver.assert(variables[y][x][id].le(1));
    //            solver.assert(variables[y][x][id].ge(0));
    //        }
    //    }
    //}
    //for y in 0..height {
    //    for x in 0..width {
    //        let mut count = Int::from_u64(0);
    //        for id in 0..ominoes.len() {
    //            for x_other in (x.max(2) - 2)..=x.min(width - 3) {
    //                for y_other in (y.max(2) - 2)..=y.min(height - 3) {
    //                    if ominoes[id][(y - y_other) * 3 + (x - x_other)] == true {
    //                        count += &variables[y_other][x_other][id];
    //                    }
    //                }
    //            }
    //        }
    //        solver.assert(count.le(1));
    //    }
    //}
    //for omino_type in 0..quantities.len() {
    //    let mut count_tiles = Int::from_u64(0);
    //    for id in 0..ids.len() {
    //        if ids[id] != omino_type {
    //            continue;
    //        }
    //        for y in 0..(height - 2) {
    //            for x in 0..(width - 2) {
    //                count_tiles += &variables[y][x][id];
    //            }
    //        }
    //    }
    //    solver.assert(count_tiles.eq(quantities[omino_type] as u64));
    //}
    //let is_valid = solver.check() == SatResult::Sat;
    //if let Some(model) = solver.get_model() {
    //    for y in 0..(height - 2) {
    //        for x in 0..(width - 2) {
    //            for id in 0..ominoes.len() {
    //                if model.eval(&variables[y][x][id], true).map(|v| v.as_i64()) == Some(Some(1)) {
    //                    println!("({x}, {y}): {}", ids[id]);
    //                }
    //            }
    //        }
    //    }
    //} else {
    //    println!("UNSAT!");
    //}
    //return is_valid;
    false
}

fn part1(input: &str) -> usize {
    let mut ominoes: Vec<Vec<bool>> = vec![];
    for line in input.lines() {
        if line.ends_with(":") {
            ominoes.push(vec![]);
        }
        if line.starts_with("#") || line.starts_with(".") {
            ominoes
                .last_mut()
                .unwrap()
                .extend(line.bytes().map(|v| v == b'#'));
        }
    }
    let first_line = input[0..input.find("x").unwrap()].rfind("\n").unwrap() + 1;
    //let (rotateable_ominoes, ids): (Vec<Vec<bool>>, Vec<usize>) = process_ominoes(&ominoes);
    //let ominoes_ref = rotateable_ominoes
    //    .iter()
    //    .map(|v| v.as_ref())
    //    .collect::<Vec<&[bool]>>();
    let mut count = 0;
    for line in input[first_line..].lines() {
        let (width, height) = line.split(":").nth(0).unwrap().split_once("x").unwrap();
        let quantities = line
            .split(": ")
            .nth(1)
            .unwrap()
            .split(" ")
            .map(|v| v.parse().unwrap())
            .collect::<Vec<usize>>();
        let total_space = ominoes
            .iter()
            .zip(quantities.iter())
            .map(|(a, b)| a.iter().map(|v| if *v { 1 } else { 0 }).sum::<usize>() * b)
            .sum::<usize>();
        let grid_space = width.parse::<usize>().unwrap() * height.parse::<usize>().unwrap();
        if grid_space > total_space {
            count += 1;
        };

        //if can_fit(
        //    ominoes_ref.as_ref(),
        //    ids.as_ref(),
        //    width.parse().unwrap(),
        //    height.parse().unwrap(),
        //    quantities,
        //) {
        //    count += 1;
        //}
    }
    return count;
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2";
    // Does not work for the actual solution to the puzzle!
    assert_eq!(part1(input), 2);
}
