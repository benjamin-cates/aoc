use aoc25::{CharGrid, Direction, Point};

fn main() {
    let input: &str = include_str!("../data/07.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let mut grid = CharGrid::new(input);
    let mut split_count = 0;
    for j in 1..grid.height() {
        for i in 0..grid.width() {
            let point: Point = (i, j).into();
            if grid[point + Direction::North] == 'S' {
                grid[point] = '|';
            }
            if grid[point + Direction::North] == '|' {
                if grid[point] == '^' {
                    split_count += 1;
                    grid[point + Direction::East] = '|';
                    grid[point + Direction::West] = '|';
                } else {
                    grid[point] = '|';
                }
            }
        }
    }
    split_count
}

fn part2(input: &str) -> usize {
    let grid = CharGrid::new(input);
    let mut timeline_count = vec![vec![0; grid.width() as usize]; grid.height() as usize];
    let start = grid.grid[0].iter().position(|v| *v == 'S').unwrap();
    timeline_count[0][start] = 1;
    for j in 1usize..(grid.height() as usize) {
        for i in 0usize..(grid.width() as usize) {
            if grid.grid[j][i] == '^' {
                timeline_count[j][i + 1] += timeline_count[j - 1][i];
                timeline_count[j][i - 1] += timeline_count[j - 1][i];
            }
            timeline_count[j][i] += timeline_count[j - 1][i];
        }
    }
    timeline_count.last().unwrap().iter().sum()
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
    assert_eq!(part1(input), 21);
    assert_eq!(part2(input), 40);
}
