// Part 1: 9 mins, 26 secs
// Part 2: 2 hr, 7 mins, 7 secs

use std::collections::HashSet;

fn main() {
    let input: &str = include_str!("../data/11.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2_new(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let mut acc = 2026;
    for mut line in input.lines() {
        line = line.split_once("acc = ").unwrap().1;
        if line.contains("if") {
            let (new_line, condition) = line.split_once(" if acc ").unwrap();
            line = new_line;
            let value: i64 = condition[2..].parse::<i64>().unwrap();
            if acc <= value && condition.contains(">") {
                continue;
            }
            if acc >= value && condition.contains("<") {
                continue;
            }
        }
        if line.contains("+") {
            acc += line[6..].parse::<i64>().expect(line);
        } else {
            let num = line.split_once(" ").unwrap().0;
            acc = num.parse::<i64>().expect(num) - acc;
        }
    }
    acc as usize
}

fn _part2(input: &str) -> usize {
    let mut options: HashSet<i64> = HashSet::new();
    options.insert(2026);
    for mut line in input.lines().rev() {
        let mut new_options = HashSet::new();
        line = line.split_once("acc = ").unwrap().1;
        let mut condition = '.';
        let mut cond_value = 0;
        let operation;
        let num;
        if line.contains("if") {
            let (new_line, cond) = line.split_once(" if acc ").unwrap();
            line = new_line;
            cond_value = cond[2..].parse::<i64>().unwrap();
            condition = if cond.contains(">") { '>' } else { '<' };
        }
        if line.contains("+") {
            operation = '+';
            num = line[6..].parse::<i64>().expect(line);
        } else {
            operation = '-';
            num = line.split_once(" ").unwrap().0.parse::<i64>().unwrap();
        }
        for x in options {
            if condition == '>' {
                if operation == '+' {
                    // Reverse: x + num if x > cond_val
                    if x - num > cond_value {
                        new_options.insert(x - num);
                    }
                } else {
                    // Reverse: num - x if x > cond_val
                    if num - x > cond_value {
                        new_options.insert(num - x);
                    }
                }
                if num - x > cond_value {
                    new_options.insert(num - x);
                }
            } else if condition == '<' {
                if operation == '+' {
                    // Reverse: x + num if x < cond_val
                    if x - num < cond_value {
                        new_options.insert(x - num);
                    }
                } else {
                    // Reverse: num - x if x < cond_val
                    if num - x < cond_value {
                        new_options.insert(num - x);
                    }
                }
                if x >= cond_value {
                    new_options.insert(x);
                }
            } else {
                if operation == '+' {
                    new_options.insert(x - num);
                } else {
                    new_options.insert(num - x);
                }
            }
        }
        options = HashSet::with_capacity(new_options.len().min(1000));
        options.extend(new_options.drain().take(1000));
    }
    options.len()
}

// Ways to is a gapless count of ways to get to that index stored as list of (start, end, count).
// It should always be in order
// For example, if ways_to is [(i64::MIN, 10, 1), (11, 12, 2), (13, i64::MAX, 1)] and the range is (8, 11) and count is 5, then the output should be [(i64::MIN, 7), (8, 10, 6), (11, 11, 7), (12, 12, 2), (13, i64::MAX, 1)]
fn add_range(ways_to: &mut Vec<(i64, i64, usize)>, range: (i64, i64), inc: usize) {
    let mut first = ways_to
        .iter()
        .enumerate()
        .find(|(_, x)| x.1 >= range.0)
        .unwrap()
        .0;
    if ways_to[first].0 < range.0 {
        let (_, b, count) = ways_to[first];
        ways_to[first].1 = range.0 - 1;
        ways_to.insert(first + 1, (range.0, b, count));
        first += 1;
    }

    let mut last = first;
    while ways_to[last].1 < range.1 {
        last += 1;
    }
    if ways_to[last].1 > range.1 {
        let (_, b, count) = ways_to[last];
        ways_to[last].1 = range.1;
        ways_to.insert(last + 1, (range.1 + 1, b, count));
    }

    for (_, _, count) in &mut ways_to[first..=last] {
        *count += inc;
    }
}

fn apply_dual(
    ways_to: Vec<(i64, i64, usize)>,
    first_end: i64,
    first_offset: i64,
    second_offset: i64,
    first_reverse: bool,
    second_reverse: bool,
) -> Vec<(i64, i64, usize)> {
    let mut out = vec![(i64::MIN, i64::MAX, 0)];
    for (a, b, count) in ways_to {
        if a <= first_end && b > first_end {
            if first_reverse {
                add_range(
                    &mut out,
                    (
                        first_offset.saturating_sub(first_end),
                        first_offset.saturating_sub(a),
                    ),
                    count,
                );
            } else {
                add_range(
                    &mut out,
                    (
                        first_offset.saturating_add(a),
                        first_offset.saturating_add(first_end),
                    ),
                    count,
                );
            }
            if second_reverse {
                add_range(
                    &mut out,
                    (
                        second_offset.saturating_sub(b),
                        second_offset.saturating_sub(first_end + 1),
                    ),
                    count,
                );
            } else {
                add_range(
                    &mut out,
                    (
                        second_offset.saturating_add(first_end + 1),
                        second_offset.saturating_add(b),
                    ),
                    count,
                );
            }
        } else if b <= first_end {
            if first_reverse {
                add_range(
                    &mut out,
                    (
                        first_offset.saturating_sub(b),
                        first_offset.saturating_sub(a),
                    ),
                    count,
                );
            } else {
                add_range(
                    &mut out,
                    (
                        first_offset.saturating_add(a),
                        first_offset.saturating_add(b),
                    ),
                    count,
                );
            }
        } else if a > first_end {
            if second_reverse {
                add_range(
                    &mut out,
                    (
                        second_offset.saturating_sub(b),
                        second_offset.saturating_sub(a),
                    ),
                    count,
                );
            } else {
                add_range(
                    &mut out,
                    (
                        second_offset.saturating_add(a),
                        second_offset.saturating_add(b),
                    ),
                    count,
                );
            }
        }
    }
    out
}

fn part2_new(input: &str) -> usize {
    // ALWAYS KEEP SORTED after each round
    let mut ways_to: Vec<(i64, i64, usize)> = vec![(i64::MIN, i64::MAX, 1)];
    for mut line in input.lines() {
        line = line.split_once("acc = ").unwrap().1;
        let mut condition = '.';
        let mut cond_value = 0;
        let operation;
        let num;
        if line.contains("if") {
            let (new_line, cond) = line.split_once(" if acc ").unwrap();
            line = new_line;
            cond_value = cond[2..].parse::<i64>().unwrap();
            condition = if cond.contains(">") { '>' } else { '<' };
        }
        if line.contains("+") {
            operation = '+';
            num = line[6..].parse::<i64>().expect(line);
        } else {
            operation = '-';
            num = line.split_once(" ").unwrap().0.parse::<i64>().unwrap();
        }
        if condition == '>' {
            if operation == '+' {
                ways_to = apply_dual(ways_to, cond_value, 0, num, false, false);
            } else {
                ways_to = apply_dual(ways_to, cond_value, 0, num, false, true);
            }
        } else if condition == '<' {
            if operation == '+' {
                ways_to = apply_dual(ways_to, cond_value - 1, num, 0, false, false);
            } else {
                ways_to = apply_dual(ways_to, cond_value - 1, num, 0, true, false);
            }
        } else if condition == '.' {
            if operation == '+' {
                ways_to.iter_mut().for_each(|x| {
                    x.0 = x.0.saturating_add(num);
                    x.1 = x.1.saturating_add(num);
                });
            }
            if operation == '-' {
                ways_to.reverse();
                ways_to.iter_mut().for_each(|x| {
                    let a = num.saturating_sub(x.1);
                    x.1 = num.saturating_sub(x.0);
                    x.0 = a;
                });
            }
        }
    }
    ways_to.iter().find(|x| x.1 >= 2026).unwrap().2
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    // Line 1: (-inf to 459: 1), (460 to 507: 2), (508 to inf, 1)
    // Line 2: (inf to )

    // Duplicate [412,460] onto [412,]
    assert_eq!(part1(input), 3545);
    assert_eq!(part2_new(input), 40);
}

#[cfg(test)]
#[test]
fn test_apply_dual_preserves_second_interval() {
    let mapped_interval = apply_dual(vec![(6, 10, 7)], 5, 0, 100, false, false);
    assert_eq!(
        mapped_interval,
        vec![(i64::MIN, 105, 0), (106, 110, 7), (111, i64::MAX, 0)]
    );

    let mapped_crossing_interval = apply_dual(vec![(1, 10, 7)], 5, 0, 100, false, false);
    assert_eq!(
        mapped_crossing_interval,
        vec![
            (i64::MIN, 0, 0),
            (1, 5, 7),
            (6, 105, 0),
            (106, 110, 7),
            (111, i64::MAX, 0)
        ]
    );
}
