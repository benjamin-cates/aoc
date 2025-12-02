// Started part 1 at 9:42. Finished at 9:48
// Started part 2 at 9:48. Finished 9:56
fn main() {
    let input: &str = include_str!("../data/01.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let mut dial_position: i32 = 50;
    let mut password: usize = 0;
    for line in input.lines() {
        if line.starts_with("R") {
            dial_position += line[1..].parse::<i32>().unwrap();
            dial_position = dial_position % 100;
        } else {
            dial_position -= line[1..].parse::<i32>().unwrap();
            dial_position = (dial_position + 10000) % 100;
        }
        if dial_position == 0 {
            password += 1;
        }
    }
    password
}

fn part2(input: &str) -> usize {
    let mut dial_position: i32 = 50;
    let mut password: usize = 0;
    for line in input.lines() {
        let mut turn_amount = line[1..].parse::<i32>().unwrap();
        password += (turn_amount as usize) / 100;
        turn_amount = turn_amount % 100;
        if line.starts_with("R") {
            if dial_position + turn_amount >= 100 {
                password += 1;
            }
            dial_position = (dial_position + turn_amount) % 100;
        } else {
            if dial_position - turn_amount <= 0 && dial_position != 0 {
                password += 1;
            }
            dial_position = (dial_position - turn_amount + 100) % 100;
        }
    }
    password
}

#[cfg(test)]
#[test]
fn test_example() {
    assert_eq!(part1("L51\nR51"), 0);
    assert_eq!(part2("L51\nR51"), 2);
    assert_eq!(part2("L50\nR1"), 1);
    assert_eq!(part2("L150"), 2);
    assert_eq!(part2("R150"), 2);
}
