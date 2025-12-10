// Started at 10:27:30

use z3::{ast::Int, Solver};

fn main() {
    let input: &str = include_str!("../data/10.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn get_min_presses(target: u32, bits: usize, buttons: &[u32]) -> usize {
    let mut output = vec![10000; 1 << bits];
    for button in buttons.iter() {
        output[*button as usize] = 1;
    }
    for _ in 1..100 {
        for i in 0..output.len() {
            if output[i] == 10000 {
                continue;
            }
            for button in buttons.iter().map(|v| *v as usize) {
                output[i ^ button] = output[i ^ button].min(output[i] + 1);
            }
        }
        if output[target as usize] != 10000 {
            return output[target as usize];
        }
    }
    println!("{output:?}");
    panic!("HELP");
}

fn part1(input: &str) -> usize {
    let mut output = 0;
    for machine in input.lines() {
        let num_lights = machine.split("]").nth(0).unwrap().len() - 1;
        let light_goal = machine[1..num_lights + 1]
            .bytes()
            .map(|v| v == b'#')
            .enumerate()
            .map(|(i, v)| if v { 1 << i } else { 0 })
            .sum::<u32>();
        let points_list = machine
            .split(" {")
            .nth(0)
            .unwrap()
            .split(" ")
            .skip(1)
            .map(|v| {
                v[1..v.len() - 1]
                    .split(",")
                    .map(|v| 1 << v.parse::<u32>().unwrap())
                    .sum::<u32>()
            })
            .collect::<Vec<u32>>();
        output += get_min_presses(light_goal, num_lights, points_list.as_slice());
    }
    output
}

fn part2(input: &str) -> usize {
    let mut total = 0;
    for machine in input.lines() {
        let num_lights = machine.split("]").nth(0).unwrap().len() - 1;
        let button_list = machine
            .split(" {")
            .nth(0)
            .unwrap()
            .split(" ")
            .skip(1)
            .map(|v| {
                v[1..v.len() - 1]
                    .split(",")
                    .map(|v| v.parse().unwrap())
                    .collect::<Vec<usize>>()
            })
            .collect::<Vec<Vec<usize>>>();
        let mut matrix: Vec<Vec<bool>> = vec![vec![false; num_lights]; button_list.len()];
        for i in 0..button_list.len() {
            for j in 0..button_list[i].len() {
                matrix[i][button_list[i][j]] = true;
            }
        }
        let goal: Vec<usize> = machine
            .split("{")
            .nth(1)
            .unwrap()
            .split("}")
            .nth(0)
            .unwrap()
            .split(",")
            .map(|v| v.parse::<usize>().unwrap())
            .collect::<Vec<usize>>();

        let solver = Solver::new();
        let variables = button_list
            .iter()
            .enumerate()
            .map(|(i, _)| Int::fresh_const(i.to_string().as_str()))
            .collect::<Vec<Int>>();
        for variable in variables.iter() {
            solver.assert(variable.gt(-1));
        }
        for i in 0..num_lights {
            let mut variable = Int::from_i64(0);
            for j in 0..button_list.len() {
                if matrix[j][i] {
                    variable = variable + &variables[j];
                }
            }
            solver.assert(&variable.eq(Int::from_u64(goal[i] as u64)));
        }
        let mut min = 10000;
        for solution in solver.solutions(variables.as_slice(), true) {
            min = min.min(
                solution
                    .iter()
                    .map(Int::as_u64)
                    .map(Option::unwrap)
                    .sum::<u64>(),
            );
        }
        total += min as usize;
    }
    total
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
    assert_eq!(part1(input), 7);
    assert_eq!(part2(input), 33);
}
