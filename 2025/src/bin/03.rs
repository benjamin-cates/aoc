// Started at 9:43:40

fn main() {
    let input: &str = include_str!("../data/03.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let mut output = 0usize;
    for bank in input.lines() {
        let first_digit = bank[0..bank.len() - 1].bytes().max().unwrap();
        let first_pos = bank.bytes().position(|v| v == first_digit).unwrap();
        let second_digit = bank[first_pos + 1..].bytes().max().unwrap();
        output += ((first_digit - b'0') * 10 + (second_digit - b'0')) as usize;
    }
    output
}

fn part2(input: &str) -> usize {
    let mut output = 0usize;
    for bank in input.lines() {
        let mut current_idx = 0;
        let mut joltage = 0 as usize;
        for char_id in 0..12 {
            let best_digit = bank[current_idx..bank.len() - 11 + char_id]
                .bytes()
                .max()
                .unwrap();
            current_idx = bank[current_idx..]
                .bytes()
                .position(|v| v == best_digit)
                .unwrap()
                + current_idx
                + 1;
            joltage *= 10;
            joltage += (best_digit - b'0') as usize;
        }
        output += joltage;
    }
    output
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "987654321111111
811111111111119
234234234234278
818181911112111";
    assert_eq!(part1(input), 357);
    assert_eq!(part2(input), 3121910778619);
}
