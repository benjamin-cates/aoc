// Time for part 1: 9 min, 7 sec
// Time for part 2: 25 min, 18 sec

use std::collections::HashMap;

fn main() {
    let input: &str = include_str!("../data/02.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn get_order(char: u8) -> usize {
    b"roygbv".iter().position(|x| *x == char).unwrap()
}

fn part1(input: &str) -> usize {
    let mut pos = 0;
    input.bytes().map(|x| get_order(x)).for_each(|next| {
        if next <= (pos % 6) {
            pos += 6 + next - (pos % 6);
        } else {
            pos += next - (pos % 6);
        }
    });
    pos
}

fn part2(input: &str) -> usize {
    let mut count: HashMap<usize, usize> = HashMap::new();
    input
        .bytes()
        .for_each(|x| *count.entry(get_order(x)).or_insert(0) += 1);
    let mut pos = 0;
    for x in [0, 5, 4, 3, 2, 1] {
        for _ in 0..(*count.get(&x).unwrap_or(&0)) {
            if x <= pos % 6 {
                pos += 6 + x - (pos % 6);
            } else {
                pos += x - (pos % 6);
            }
        }
    }
    pos
}

#[cfg(test)]
#[test]
fn test_example() {
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);
    assert_eq!(part2("groovyyoyo"), 55);
    assert_eq!(part2("vrvbvg"), 33);
    assert_eq!(part2("roygbvroygbvroygbv"), 103);
}
