use std::collections::VecDeque;
// 4546214638 too high
// 1384684470 too low
// 325931520 wrong

use aoc25::{Direction, Point};

fn main() {
    let input: &str = include_str!("../data/09.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let points = input
        .lines()
        .map(|point| {
            (
                point.split(",").nth(0).unwrap().parse::<usize>().unwrap(),
                point.split(",").nth(1).unwrap().parse::<usize>().unwrap(),
            )
        })
        .collect::<Vec<(usize, usize)>>();
    let mut biggest = 0;
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            biggest = biggest.max(
                (points[i].0.abs_diff(points[j].0) + 1) * (points[i].1.abs_diff(points[j].1) + 1),
            );
        }
    }
    biggest
}
fn direction(one: Point, two: Point) -> Direction {
    if two.x() > one.x() {
        Direction::East
    } else if two.x() < one.x() {
        Direction::West
    } else if two.y() > one.y() {
        Direction::South
    } else {
        Direction::North
    }
}

fn part2(input: &str) -> usize {
    let mut points = input
        .lines()
        .map(|point| {
            (
                point.split(",").nth(0).unwrap().parse::<usize>().unwrap(),
                point.split(",").nth(1).unwrap().parse::<usize>().unwrap(),
            )
                .into()
        })
        .collect::<VecDeque<Point>>();
    let leftmost = points.iter().map(|v| v.x()).min().unwrap();
    let leftmost_idx = points.iter().position(|v| v.x() == leftmost).unwrap();
    for _ in 0..leftmost_idx {
        let front = points.pop_front();
        points.push_back(front.unwrap());
    }
    points.push_back(points[0]);
    points.push_back(points[1]);
    let mut fail_points = vec![];

    let mut dangerous = [true, false, true, true];
    for i in 1..(points.len() - 1) {
        let from = direction(points[i - 1], points[i]);
        let to = direction(points[i], points[i + 1]);
        let normal_vector = match (to, dangerous) {
            (Direction::North, [false, _, _, _]) => Direction::West,
            (Direction::North, [true, _, _, _]) => Direction::East,
            (Direction::South, [_, _, true, _]) => Direction::East,
            (Direction::South, [_, _, false, _]) => Direction::West,
            (Direction::East, [_, true, _, _]) => Direction::South,
            (Direction::East, [_, false, _, _]) => Direction::North,
            (Direction::West, [false, _, _, _]) => Direction::North,
            (Direction::West, [true, _, _, _]) => Direction::South,
        };
        if points[i].x().abs_diff(points[i + 1].x()) + points[i].y().abs_diff(points[i + 1].y())
            > 100
        {
            let midpoint = points[i] + points[i + 1];
            fail_points.push(Point::from((midpoint.x() / 2, midpoint.y() / 2)) + normal_vector);
        }
        if from == Direction::North && to == Direction::East {
            dangerous = [dangerous[0], dangerous[0], dangerous[0], dangerous[1]];
        } else if from == Direction::North && to == Direction::West {
            dangerous = [dangerous[1], dangerous[1], dangerous[0], dangerous[1]];
        } else if from == Direction::South && to == Direction::East {
            dangerous = [dangerous[2], dangerous[3], dangerous[2], dangerous[2]];
        } else if from == Direction::South && to == Direction::West {
            dangerous = [dangerous[2], dangerous[3], dangerous[3], dangerous[3]];
        } else if from == Direction::East && to == Direction::South {
            dangerous = [dangerous[1], dangerous[1], dangerous[3], dangerous[1]];
        } else if from == Direction::East && to == Direction::North {
            dangerous = [dangerous[1], dangerous[3], dangerous[3], dangerous[3]];
        } else if from == Direction::West && to == Direction::South {
            dangerous = [dangerous[0], dangerous[0], dangerous[0], dangerous[2]];
        } else if from == Direction::West && to == Direction::North {
            dangerous = [dangerous[2], dangerous[0], dangerous[2], dangerous[2]];
        }
        if dangerous[0] {
            fail_points.push(points[i] + Direction::North + Direction::West);
        }
        if dangerous[0] && dangerous[1] {
            fail_points.push(points[i] + Direction::North);
        }
        if dangerous[1] {
            fail_points.push(points[i] + Direction::North + Direction::East);
        }
        if dangerous[0] && dangerous[2] {
            fail_points.push(points[i] + Direction::West);
        }
        if dangerous[1] && dangerous[3] {
            fail_points.push(points[i] + Direction::East);
        }
        if dangerous[2] {
            fail_points.push(points[i] + Direction::South + Direction::West);
        }
        if dangerous[2] && dangerous[3] {
            fail_points.push(points[i] + Direction::South);
        }
        if dangerous[3] {
            fail_points.push(points[i] + Direction::South + Direction::East);
        }
    }
    assert_eq!(dangerous, [true, false, true, true]);
    let mut biggest = 0;
    for i in 0..points.len() {
        'second: for j in i + 1..points.len() {
            let this = (points[i].x().abs_diff(points[j].x()) + 1)
                * (points[i].y().abs_diff(points[j].y()) + 1);
            if this < biggest {
                continue 'second;
            }
            let minx = points[i].x().min(points[j].x());
            let maxx = points[i].x().max(points[j].x());
            let miny = points[i].y().min(points[j].y());
            let maxy = points[i].y().max(points[j].y());
            for trial in fail_points.iter() {
                if minx <= trial.x() && trial.x() <= maxx && miny <= trial.y() && trial.y() <= maxy
                {
                    continue 'second;
                }
            }
            biggest = this;
        }
    }
    biggest as usize
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3";
    assert_eq!(part1(input), 50);
    assert_eq!(part2(input), 24);
}
