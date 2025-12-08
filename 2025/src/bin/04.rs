use aoc25::{CharGrid, Direction, Point};
// Part 1: 1272 too low

// Started at 9:58:00
fn main() {
    let input: &str = include_str!("../data/04.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let grid = CharGrid::new(input);
    let mut count = 0;
    for point in grid.find_all('@') {
        let points = [
            point + Direction::North,
            point + Direction::North + Direction::East,
            point + Direction::North + Direction::West,
            point + Direction::West,
            point + Direction::East,
            point + Direction::South,
            point + Direction::South + Direction::East,
            point + Direction::South + Direction::West,
        ];
        if points
            .iter()
            .map(|point| {
                if grid.get(point) == Some('@') {
                    1usize
                } else {
                    0
                }
            })
            .sum::<usize>()
            < 4
        {
            count += 1;
        }
    }
    count
}

fn part2(input: &str) -> usize {
    let mut grid = CharGrid::new(input);
    let mut total_count = 0;
    loop {
        let mut loop_count = 0;
        for point in grid.find_all('@').collect::<Vec<Point>>() {
            let points = [
                point + Direction::North,
                point + Direction::North + Direction::East,
                point + Direction::North + Direction::West,
                point + Direction::West,
                point + Direction::East,
                point + Direction::South,
                point + Direction::South + Direction::East,
                point + Direction::South + Direction::West,
            ];
            if points
                .iter()
                .map(|point| {
                    if grid.get(point) == Some('@') {
                        1usize
                    } else {
                        0
                    }
                })
                .sum::<usize>()
                < 4
            {
                grid[point] = 'x';
                loop_count += 1;
            }
        }
        total_count += loop_count;
        if loop_count == 0 {
            break;
        }
    }
    total_count
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";
    assert_eq!(part1(input), 13);
    assert_eq!(part2(input), 43);
}
