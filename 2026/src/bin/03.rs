// Time for part 1: 20 min, 46 seconds
// Time for part 2: 33 min, 14 seconds
use aoc26::{CharGrid, Point};

fn main() {
    let input: &str = include_str!("../data/03.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let grid = CharGrid::new(input);
    let mut count = 0;
    for (Point(x, y), _) in grid.iter_points() {
        if grid.get((x, y)) != Some('#') {
            continue;
        }
        for size in 1..grid.width() {
            if grid.get((x + size, y + size)) != Some('#') {
                continue;
            } else if grid.get((x + size, y)) != Some('#') {
                continue;
            } else if grid.get((x, y + size)) != Some('#') {
                continue;
            }
            count += 1;
        }
    }
    count
}

fn part2(input: &str) -> usize {
    let grid = CharGrid::new(input);
    let mut count = 0;
    for (Point(x1, y1), _) in grid.iter_points() {
        if grid.get((x1, y1)) != Some('#') {
            continue;
        }
        for (Point(x2, y2), _) in grid.iter_points() {
            if y2 < y1 || x2 <= x1 {
                continue;
            } else if grid.get((x2, y2)) != Some('#') {
                continue;
            } else if grid.get((x1 - (y2 - y1), y1 + (x2 - x1))) != Some('#') {
                continue;
            } else if grid.get((x2 - (y2 - y1), y2 + (x2 - x1))) != Some('#') {
                continue;
            }
            count += 1;
        }
    }
    count
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "#.#.#
.....
#.#.#
.....
#.#.#";
    assert_eq!(part1(input), 5);
    assert_eq!(
        part1(
            ".....
.....
.##..
.##..
....."
        ),
        1
    );
    assert_eq!(
        part1(
            "#####
#####
#####
#####
#####"
        ),
        30
    );
    assert_eq!(
        part1(
            "#..#
.##.
.##.
#..#"
        ),
        2
    );
    assert_eq!(
        part1(
            "#...#
.....
..#.#
.....
#.#.#"
        ),
        2
    );
    assert_eq!(part2(input), 6);
    assert_eq!(
        part2(
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
        ),
        6
    );
    assert_eq!(
        part2(
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
        ),
        6
    );
    assert_eq!(
        part2(
            "#######
#######
#######
#######
#######
#######
#######"
        ),
        196
    );
}
