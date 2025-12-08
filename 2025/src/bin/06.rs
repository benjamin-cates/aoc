use aoc25::CharGrid;

fn main() {
    let input: &str = include_str!("../data/06.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let number_grid: Vec<Vec<usize>> = input
        .lines()
        .rev()
        .skip(1)
        .map(|line| {
            line.split(" ")
                .filter(|v| v.len() != 0)
                .map(|num| num.parse().expect(num))
                .collect()
        })
        .collect();
    let operators: Vec<char> = input
        .lines()
        .rev()
        .next()
        .unwrap()
        .split(" ")
        .filter(|v| v.len() != 0)
        .map(|v| v.chars().next().unwrap())
        .collect();
    let mut total = 0;
    for i in 0..operators.len() {
        if operators[i] == '*' {
            total += number_grid.iter().map(|v| v[i]).product::<usize>();
        } else if operators[i] == '+' {
            total += number_grid.iter().map(|v| v[i]).sum::<usize>();
        }
    }
    total
}

fn part2(input: &str) -> usize {
    let grid = CharGrid::new(input);

    let mut total = 0;
    let mut num_list = vec![];
    let mut prev_op = '+';
    for i in 0..grid.width() {
        let mut number = 0;
        for j in 0..(grid.height() - 1) {
            if grid.get((i, j)) != Some(' ') {
                number *= 10;
                number += (grid.get((i, j)).unwrap() as u8 - b'0') as usize;
            }
        }
        if number != 0 {
            num_list.push(number);
        } else {
            if prev_op == '*' {
                total += num_list.iter().product::<usize>();
                num_list.clear();
            }
            if prev_op == '+' {
                total += num_list.iter().sum::<usize>();
                num_list.clear();
            }
        }
        let op = grid.get((i, grid.height() - 1));
        if op != Some(' ') {
            prev_op = op.unwrap();
        }
    }
    if prev_op == '*' {
        total += num_list.iter().product::<usize>();
        num_list.clear();
    }
    if prev_op == '+' {
        total += num_list.iter().sum::<usize>();
        num_list.clear();
    }
    total
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  ";
    assert_eq!(part1(input), 4277556);
    assert_eq!(part2(input), 3263827);
}
