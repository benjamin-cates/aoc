// Started at 11:12:00

fn main() {
    let input: &str = include_str!("../data/05.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let (ranges, ids) = input.split_once("\n\n").unwrap();
    let mut fresh: Vec<(usize, usize)> = Vec::new();
    for range in ranges.lines() {
        let (start, end) = range.split_once("-").unwrap();
        fresh.push((start.parse().unwrap(), end.parse().unwrap()));
    }
    fresh.sort_by(|a, b| a.0.cmp(&b.0));
    let mut count = 0;
    for id in ids.lines().map(|v| v.parse::<usize>().unwrap()) {
        for (start, end) in fresh.iter() {
            if *start > id {
                break;
            }
            if *end >= id {
                count += 1;
                break;
            }
        }
    }
    count
}

fn part2(input: &str) -> usize {
    let (ranges, _) = input.split_once("\n\n").unwrap();
    let mut fresh: Vec<(usize, usize)> = Vec::new();
    for range in ranges.lines() {
        let (start, end) = range.split_once("-").unwrap();
        fresh.push((start.parse().unwrap(), end.parse().unwrap()));
    }
    fresh.sort_by(|a, b| a.0.cmp(&b.0));
    let mut i = 0;
    while i < fresh.len() - 1 {
        if fresh[i + 1].0 <= fresh[i].1 + 1 {
            fresh[i].1 = fresh[i + 1].1.max(fresh[i].1);
            fresh.remove(i + 1);
            continue;
        }
        i += 1;
    }
    fresh.iter().map(|(start, end)| end - start + 1).sum()
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "3-5
10-14
16-20
12-18

1
5
8
11
17
32";
    assert_eq!(part1(input), 3);
    assert_eq!(part2(input), 0);
}
