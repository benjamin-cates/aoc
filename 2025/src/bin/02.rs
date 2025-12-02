// Started at 10:34:30

fn main() {
    let input: &str = include_str!("../data/02.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let ranges = input
        .split(",")
        .map(|range| {
            let (l, r) = range.split_once("-").unwrap();
            return (l.parse::<usize>().unwrap(), r.parse::<usize>().unwrap());
        })
        .collect::<Vec<_>>();
    let mut output = 0;
    for range in ranges {
        let first_digit_count = range.0.ilog10() + 1;
        let second_digit_count = range.1.ilog10() + 1;
        let mut digit_count = first_digit_count;
        if digit_count % 2 == 1 {
            digit_count = range.1.ilog10() + 1;
            if digit_count % 2 == 1 {
                continue;
            }
        }
        let first_half_min = if first_digit_count % 2 == 0 {
            range.0 / (10usize).pow(digit_count / 2)
        } else {
            (10usize).pow(second_digit_count / 2 - 1)
        };
        let first_half_max = if second_digit_count % 2 == 0 {
            range.1 / (10usize).pow(digit_count / 2)
        } else {
            (10usize).pow(first_digit_count / 2) - 1
        };
        for digit in first_half_min..=first_half_max {
            let full_num = digit + digit * (10usize).pow(digit_count / 2);
            if full_num >= range.0 && full_num <= range.1 {
                output += full_num
            }
        }
    }
    output
}

fn part2(input: &str) -> usize {
    let ranges = input
        .split(",")
        .map(|range| {
            let (l, r) = range.split_once("-").unwrap();
            return (l.parse::<usize>().unwrap(), r.parse::<usize>().unwrap());
        })
        .collect::<Vec<_>>();
    let mut output = 0;
    for range in ranges {
        'num: for number in (range.0)..=(range.1) {
            let string = number.to_string();
            'digit_id: for digit_id in 1..=string.len() / 2 {
                if !string.len().is_multiple_of(digit_id) {
                    continue;
                }
                for index in 1..string.len() / digit_id {
                    if string[0..digit_id] != string[index * digit_id..(index + 1) * digit_id] {
                        continue 'digit_id;
                    }
                }
                output += number;
                continue 'num;
            }
        }
    }
    output
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,\
                 446443-446449,38593856-38593862,565653-565659,824824821-824824827,\
                 2121212118-2121212124";
    assert_eq!(part1(input), 1227775554);
    assert_eq!(part2(input), 4174379265);
}
