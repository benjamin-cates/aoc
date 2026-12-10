// Part 1: 35 mins, 48 secs
// Part 2:

use std::collections::{btree_map::Entry::Occupied, hash_map::Entry::Vacant, HashMap};

use aoc26::{CharGrid, Point};

fn main() {
    let input: &str = include_str!("../data/09.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let mut grid = CharGrid::new(input);
    let mut count = 1;
    while count != 0 {
        count = 0;
        for x in 0..(grid.width() as i64) {
            for y in 0..(grid.height() as i64) {
                if grid.get((x, y)) != Some('.') {
                    continue;
                }
                // Get which adjacent cells are open to connect
                let left = match grid.get((x - 1, y)) {
                    Some('.') => None,
                    Some('F' | '-' | 'L') => Some(true),
                    _ => Some(false),
                };
                let right = match grid.get((x + 1, y)) {
                    Some('.') => None,
                    Some('7' | '-' | 'J') => Some(true),
                    _ => Some(false),
                };
                let up = match grid.get((x, y - 1)) {
                    Some('.') => None,
                    Some('7' | '|' | 'F') => Some(true),
                    _ => Some(false),
                };
                let down = match grid.get((x, y + 1)) {
                    Some('.') => None,
                    Some('L' | '|' | 'J') => Some(true),
                    _ => Some(false),
                };
                // If exactly two are open to connecting, connect them
                if let Some(new_char) = match (
                    up.unwrap_or(true),
                    down.unwrap_or(true),
                    left.unwrap_or(true),
                    right.unwrap_or(true),
                ) {
                    (true, true, false, false) => Some('|'),
                    (true, false, true, false) => Some('J'),
                    (true, false, false, true) => Some('L'),
                    (false, true, true, false) => Some('7'),
                    (false, true, false, true) => Some('F'),
                    (false, false, true, true) => Some('-'),
                    _ => None,
                } {
                    grid.set((x, y), new_char);
                    count += 1;
                }
                // If exactly two HAVE TO connect, connect them
                if let Some(new_char) = match (
                    up.unwrap_or(false),
                    down.unwrap_or(false),
                    left.unwrap_or(false),
                    right.unwrap_or(false),
                ) {
                    (true, true, false, false) => Some('|'),
                    (true, false, true, false) => Some('J'),
                    (true, false, false, true) => Some('L'),
                    (false, true, true, false) => Some('7'),
                    (false, true, false, true) => Some('F'),
                    (false, false, true, true) => Some('-'),
                    _ => None,
                } {
                    grid.set((x, y), new_char);
                    count += 1;
                }
            }
        }
    }
    grid.iter_points()
        .map(|(Point(x,y), c)| match c {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        } * (1+ y + 1000*x))
        .sum::<i64>() as usize
}

fn make_connection(connections: &mut HashMap<Point, Point>, a: Point, b: Point) {}

fn part2(input: &str) -> usize {
    // I got too many things to do to actually write out the code for this and figure out the indexing, but here's how I would solve it:

    //Encode the current map as a graph where each shared edge between two characters is a node and each character is an edge. For example, the character 7 would be an edge between that characters left side and it's bottom side. This would make a graph with twice as many nodes as characters, but it would allow you to do exact answers.

    // Start by deducing as many links as possible using part 1. Then encode the current map in this graph format, but instead of linking nodes in a consecutive way, skip to the end. For example, the map F--J would have an edge going directly from the bottom part of the F to the top part of the J. Since there are no splits, this should work simply and prevent loops. For the "." character, create a list of potential linkages.

    // Now, continue to deduce character possibilities by eliminating "." possibilities that would create a loop. Since the loop components are already collapsed, if you tried to add an edge that would create a loop, the edge is already in the graph as a shortcut, so you can rule out that edge very quickly.

    // If there is ever a point where no more simple deductions can be made, choose a "." character that has only two possibilities and pick one randomly. Do a depth-first search through the space of non-looping maps until you find one that is completed.

    // Because my puzzle solution for part 1 had around 1800 unresolved characters, I believe this solution would properly find the right map without having to test all of those possibilities, since small loops are pruned out early and only major decisions (cutting search space in half before rerunning) are made.

    0
}

#[cfg(test)]
#[test]
fn test_example() {
    assert_eq!(
        part1(
            "F-7
|#|
L-J"
        ),
        50104
    );
    let input = "...#..
......
F...F.
L..7..
......
...#..";
    assert_eq!(part1(input), 290521);
    assert_eq!(
        part1(
            "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."
        ),
        1853455
    );
    assert_eq!(part2(input), 0);
}
