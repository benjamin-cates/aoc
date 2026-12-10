// Part 1: 15 mins, 20 secs
use std::collections::{HashMap, HashSet};

use aoc26::{lazy_graph, CharGrid, Direction, LazyGraph, Point, StaticGraph};

fn main() {
    let input: &str = include_str!("../data/10.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let mut region_counts: Vec<usize> = vec![];
    for region in input.split("\n\n") {
        let grid = CharGrid::new(region);
        let mut starts: Vec<Point> = vec![];
        let mut ends: HashSet<Point> = HashSet::new();
        let mut graph: StaticGraph<Point> = StaticGraph::new();
        for (point, char) in grid.iter_points() {
            if char == '#' {
                continue;
            }
            for dir in [
                Direction::North,
                Direction::South,
                Direction::East,
                Direction::West,
            ] {
                if matches!(grid.get(point + dir), Some('.' | 'S' | '@')) {
                    graph = graph.add_undirected_edges([(point, point + dir)].into_iter());
                }
            }
            if char == '@' {
                starts.push(point);
            }
            if char == 'S' {
                ends.insert(point);
            }
        }
        let mut region_count = 0;
        for start in starts.iter() {
            region_count += graph.dijkstras(start, |x| ends.contains(x)).unwrap().len() - 1;
        }
        region_counts.push(region_count)
    }
    region_counts.iter().product()
}

fn part2(input: &str) -> usize {
    let mut region_counts: Vec<usize> = vec![];
    for region in input.split("\n\n") {
        let grid = CharGrid::new(region);
        let mut starts: Vec<Point> = vec![];
        let mut ends: HashSet<Point> = HashSet::new();
        for (point, char) in grid.iter_points() {
            if char == '@' {
                starts.push(point);
            }
            if char == 'S' {
                ends.insert(point);
            }
        }
        let grid2 = grid.clone();
        let lazy_graph: LazyGraph<Vec<Point>, _, _> =
            LazyGraph::from_fn(move |points: &Vec<Point>| {
                Direction::iter_all()
                    .map(|dir| {
                        points
                            .iter()
                            .map(|x| {
                                if matches!(grid2.get(x + dir), Some('.' | '@' | 'S')) {
                                    x + dir
                                } else {
                                    *x
                                }
                            })
                            .collect::<Vec<Point>>()
                    })
                    .filter(|x| x != points)
                    .map(|x| (x, 1))
                    .collect::<Vec<_>>()
                    .into_iter()
            });
        region_counts.push(
            lazy_graph
                .dijkstras(&starts, |points| {
                    points.iter().all(|x| grid.get(x) == Some('S'))
                })
                .unwrap()
                .len()
                - 1,
        );
        println!("{region_counts:?}");
    }
    region_counts.iter().product()
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "#####
#@..#
#...#
#..S#
#####

###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
    assert_eq!(part1(input), 48384 * 4);
    assert_eq!(part2(input), 11424);
}
