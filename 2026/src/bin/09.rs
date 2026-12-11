// Part 1: 35 mins, 48 secs
// Part 2:

use std::collections::{HashMap};

use aoc26::{CharGrid, Point};

fn main() {
    let input: &str = include_str!("../data/09.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn score_grid(grid: &CharGrid) -> usize {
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

// Returns issues. Err(true) mean a loop was detected. Err(false) means an impossible square was detected.
fn obvious_pipes(grid: &mut CharGrid, connections: &mut HashMap<EdgeNode, EdgeNode>) -> Result<(),bool> {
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
                    let (left, right) = get_edge_nodes(x,y,new_char).unwrap();
                    if !add_connections(connections, left, right) {
                        return Err(true);
                    }
                    count += 1;
                    continue;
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
                    let (left, right) = get_edge_nodes(x,y,new_char).unwrap();
                    if !add_connections(connections, left, right) {
                        return Err(true);
                    }
                    count += 1;
                }
                // If 3 HAVE TO connect
                if [up.unwrap_or(false),down.unwrap_or(false),left.unwrap_or(false),right.unwrap_or(false)].iter().filter(|x| **x == true).count() >= 3 {
                    return Err(false);
                }
                // If less than 2 are available to connect
                if [up.unwrap_or(true),down.unwrap_or(true),left.unwrap_or(true),right.unwrap_or(true)].iter().filter(|x| **x).count() < 2 {
                    return Err(false);
                }
            }
        }
    }
    Ok(())
}

fn part1(input: &str) -> usize {
    let mut grid = CharGrid::new(input);
    let mut connections = HashMap::new();
    obvious_pipes(&mut grid, &mut connections).expect("part 1 pipe constraints should be consistent");
    score_grid(&grid)
}

/// Vert refers to the top of any given cell and Horiz is the left of any cell
#[derive(Clone,Copy,Hash,Eq,PartialEq)]
enum EdgeNode {
    Horiz(i64, i64),
    Vert(i64, i64),
}
use EdgeNode::*;

fn get_edge_nodes(x: i64, y: i64, c: char) -> Option<(EdgeNode, EdgeNode)> {
    match c {
        '|' => Some((Vert(x,y),Vert(x,y+1))),
        '-' => Some((Horiz(x,y),Horiz(x+1,y))),
        'J' => Some((Horiz(x,y),Vert(x,y))),
        'L' => Some((Horiz(x+1,y),Vert(x,y))),
        '7' => Some((Horiz(x,y),Vert(x,y+1))),
        'F' => Some((Horiz(x+1,y),Vert(x,y+1))),
        '.' => None,
        '#' => None,
        _ => panic!(),
    }
}

fn add_connections(shortcuts: &mut HashMap<EdgeNode,EdgeNode>, mut left: EdgeNode, mut right: EdgeNode) -> bool {
    if shortcuts.get(&left) == Some(&right) || shortcuts.get(&right) == Some(&left) {
        return false;
    }
    if let Some(new_left) = shortcuts.get(&left) {
        left = *new_left;
    }
    if let Some(new_right) = shortcuts.get(&right) {
        right = *new_right;
    }
    shortcuts.insert(left,right);
    shortcuts.insert(right,left);
    true
}

fn part2_dfs(grid: &mut CharGrid, connections: &mut HashMap<EdgeNode,EdgeNode>) -> Option<(usize,CharGrid)> {

    if let Err(looping) = obvious_pipes(grid,connections) {
        // If error was caused by a loop and there are no unknowns left, return success
        if looping {
            if grid.iter_points().filter(|(_p,c)| c == &'.').count() == 0 {
                return Some((score_grid(grid), grid.clone()));
            }
        }
        return None;
    }
    // Pick first '.' character:
    if let Some((Point(x,y), _c)) = grid.iter_points().filter(|(_p,c)| c == &'.').nth(0) {
        let left = match grid.get((x - 1, y)) {
            Some('.' | 'F' | '-' | 'L') => true,
            _ => false,
        };
        let right = match grid.get((x + 1, y)) {
            Some('.' | '7' | '-' | 'J') => true,
            _ => false,
        };
        let up = match grid.get((x, y - 1)) {
            Some('.' | '7' | '|' | 'F') => true,
            _ => false,
        };
        let down = match grid.get((x, y + 1)) {
            Some('.' | 'L' | '|' | 'J') => true,
            _ => false,
        };
        let must_left = matches!(grid.get((x - 1, y)), Some('F' | '-' | 'L'));
        let must_right = matches!(grid.get((x + 1, y)), Some('7' | '-' | 'J'));
        let must_up = matches!(grid.get((x, y - 1)), Some('7' | '|' | 'F'));
        let must_down = matches!(grid.get((x, y + 1)), Some('L' | '|' | 'J'));
        let mut tries: Vec<char> = vec![];
        if left && right && !must_up && !must_down {
            tries.push('-');
        }
        if left && up && !must_down && !must_right {
            tries.push('J');
        }
        if left && down && !must_up && !must_right {
            tries.push('7');
        }
        if right && up && !must_down && !must_left {
            tries.push('L');
        }
        if right && down && !must_up && !must_left {
            tries.push('F');
        }
        if up && down && !must_left && !must_right {
            tries.push('|');
        }
        for my_try in tries {
            let mut grid_clone = grid.clone();
            let mut connections_clone = connections.clone();
            let (left,right) = get_edge_nodes(x,y,my_try).unwrap();
            grid_clone.set((x,y),my_try);
            if !add_connections(&mut connections_clone, left, right) {
                continue;
            }
            let Some(out) = part2_dfs(&mut grid_clone, &mut connections_clone) else {
                continue;
            };
            return Some(out);
        }
        return None
    }
    else {
        return Some((score_grid(grid),grid.clone()));
    }
}


fn part2(input: &str) -> usize {
    let mut grid = CharGrid::new(input);
    let mut shortcuts: HashMap<EdgeNode, EdgeNode> = HashMap::new();
    for (left,right) in grid.iter_points().map(|(Point(x,y), c)| get_edge_nodes(x,y,c)).filter_map(|x| x) {
        add_connections(&mut shortcuts, left, right);
    }

    // DFS time!!
    let out = part2_dfs(&mut grid, &mut shortcuts).unwrap();
    println!("{}",out.1);
    out.0



    // I got too many things to do to actually write out the code for this and figure out the indexing, but here's how I would solve it:

    //Encode the current map as a graph where each shared edge between two characters is a node and each character is an edge. For example, the character 7 would be an edge between that characters left side and it's bottom side. This would make a graph with twice as many nodes as characters, but it would allow you to do exact answers.

    // Start by deducing as many links as possible using part 1. Then encode the current map in this graph format, but instead of linking nodes in a consecutive way, skip to the end. For example, the map F--J would have an edge going directly from the bottom part of the F to the top part of the J. Since there are no splits, this should work simply and prevent loops. For the "." character, create a list of potential linkages.

    // Now, continue to deduce character possibilities by eliminating "." possibilities that would create a loop. Since the loop components are already collapsed, if you tried to add an edge that would create a loop, the edge is already in the graph as a shortcut, so you can rule out that edge very quickly.

    // If there is ever a point where no more simple deductions can be made, choose a "." character that has only two possibilities and pick one randomly. Do a depth-first search through the space of non-looping maps until you find one that is completed.

    // Because my puzzle solution for part 1 had around 1800 unresolved characters, I believe this solution would properly find the right map without having to test all of those possibilities, since small loops are pruned out early and only major decisions (cutting search space in half before rerunning) are made.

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
    assert_eq!(part2(input), 662985);
    assert_eq!(part2("..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."), 2663193);
}
