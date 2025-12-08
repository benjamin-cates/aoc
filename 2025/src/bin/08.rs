// Started at 9:55:30

use std::mem;

fn main() {
    let input: &str = include_str!("../data/08.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input, 1000), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn parse_point(line: &str) -> (usize, usize, usize) {
    (
        line.split(",").nth(0).unwrap().parse().unwrap(),
        line.split(",").nth(1).unwrap().parse().unwrap(),
        line.split(",").nth(2).unwrap().parse().unwrap(),
    )
}

fn dist_sq(one: (usize, usize, usize), two: (usize, usize, usize)) -> usize {
    (one.0.abs_diff(two.0)).pow(2) + (one.1.abs_diff(two.1)).pow(2) + (one.2.abs_diff(two.2)).pow(2)
}

fn part1(input: &str, conn_count: usize) -> usize {
    let points = input.lines().map(parse_point).collect::<Vec<_>>();
    let mut distances = vec![];
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            distances.push((i, j, dist_sq(points[i], points[j])));
        }
    }
    distances.sort_by(|a, b| a.2.cmp(&b.2).reverse());
    let mut groups = (0..points.len()).collect::<Vec<usize>>();
    let mut members = (0..points.len())
        .map(|v| vec![v])
        .collect::<Vec<Vec<usize>>>();
    for _ in 0..conn_count {
        let shortest = distances.pop().unwrap();
        let mut old_members = vec![];
        mem::swap(
            &mut old_members,
            members.get_mut(groups[shortest.1]).unwrap(),
        );
        for i in old_members.iter() {
            groups[*i] = groups[shortest.0];
        }
        members[groups[shortest.0]].extend_from_slice(old_members.as_slice());
    }
    let mut group_sizes: Vec<usize> = members.iter().map(|v| v.len()).collect();
    group_sizes.sort_by(|a, b| a.cmp(b).reverse());
    return group_sizes[0] * group_sizes[1] * group_sizes[2];
}

fn part2(input: &str) -> usize {
    let points = input.lines().map(parse_point).collect::<Vec<_>>();
    let mut distances = vec![];
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            distances.push((i, j, dist_sq(points[i], points[j])));
        }
    }
    distances.sort_by(|a, b| a.2.cmp(&b.2).reverse());
    let mut groups = (0..points.len()).collect::<Vec<usize>>();
    let mut members = (0..points.len())
        .map(|v| vec![v])
        .collect::<Vec<Vec<usize>>>();
    loop {
        let shortest = distances.pop().unwrap();
        if groups[shortest.0] != groups[shortest.1]
            && members[groups[shortest.0]].len() + members[groups[shortest.1]].len() == points.len()
        {
            return points[shortest.0].0 * points[shortest.1].0;
        }
        let mut old_members = vec![];
        mem::swap(
            &mut old_members,
            members.get_mut(groups[shortest.1]).unwrap(),
        );
        for i in old_members.iter() {
            groups[*i] = groups[shortest.0];
        }
        members[groups[shortest.0]].extend_from_slice(old_members.as_slice());
    }
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";
    assert_eq!(part1(input, 10), 40);
    assert_eq!(part2(input), 0);
}
