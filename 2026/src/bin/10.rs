// Part 1: 15 mins, 20 secs
// Part 2: Took so long idk
use std::collections::{HashMap, HashSet};

use aoc26::{CharGrid, Direction, LazyGraph, Point, StaticGraph};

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
        let mut ends: Vec<Point> = Vec::new();
        for (point, char) in grid.iter_points() {
            if char == '@' {
                starts.push(point);
            }
            if char == 'S' {
                ends.push(point);
            }
        }
        let grid2 = grid.clone();
        let grid_ref = &grid2;
        let lazy_graph: LazyGraph<[(i8, i8); 12], _, _> =
            LazyGraph::from_fn(move |points: &[(i8, i8); 12]| {
                let p1 = *points;
                let p2 = *points;
                Direction::iter_all()
                    .map(move |dir| {
                        p1.clone().map(|x| {
                            let ahead = (x.0 + dir.step().0 as i8, x.1 + dir.step().1 as i8);
                            if matches!(
                                grid_ref.get((ahead.0 as i64, ahead.1 as i64)),
                                Some('.' | '@' | 'S')
                            ) {
                                ahead
                            } else {
                                x
                            }
                        })
                    })
                    .filter(move |x| x != &p2)
                    .map(move |x| (x, 1))
            });
        let mut iter = starts.into_iter();
        let mut end_iter = ends.into_iter();
        let starts = &std::array::from_fn(|x| {
                        iter.next()
                            .map(|x| (x.0 as i8, x.1 as i8))
                            .unwrap_or_default()
                    });
        let ends = &std::array::from_fn(|x| {end_iter.next().map(|x| (x.0 as i8, x.1 as i8)).unwrap_or_default()});
        region_counts.push(
            lazy_graph
                .dijkstras_just_cost(
                    starts,
                    |points| points == *ends
                )
                .unwrap() as usize,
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
