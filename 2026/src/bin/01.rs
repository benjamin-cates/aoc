// Start time: 09:54:20 PM
// Part 1 solve time: 10:02:54 PM (took 8 mins, 34 seconds)
// Part 2 solve time: 10:03:47 PM (took 9 mins, 27 seconds)
// Delta time: 53 seconds

use std::collections::HashMap;

fn main() {
    let input: &str = include_str!("../data/01.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let mut map: HashMap<usize, usize> = HashMap::new();
    input.lines().for_each(|val: &str| {
        *map.entry(val.parse::<usize>().unwrap()).or_insert(0) += 1;
    });
    let mut best = map.iter().collect::<Vec<_>>();
    best.sort_by(|a, b| a.1.cmp(b.1).reverse());
    best[0].0 * best[1].0 * best[2].0
}

fn part2(input: &str) -> usize {
    let mut map: HashMap<usize, usize> = HashMap::new();
    input.lines().for_each(|val: &str| {
        *map.entry(val.parse::<usize>().unwrap()).or_insert(0) += 1;
    });
    let mut best = map.iter().collect::<Vec<_>>();
    best.sort_by(|a, b| a.1.cmp(b.1));
    best[0].0 * best[1].0 * best[2].0
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    assert_eq!(part1(input), 186276);
    assert_eq!(part2(input), 193050);
}
