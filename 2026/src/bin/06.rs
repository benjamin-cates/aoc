// Part 1: 12 mins, 3 secs
// Part 2: I had to go to work. Also got a lot of bugs. Maybe like 4 hours idk....
use std::collections::{HashMap, HashSet};

use aoc26::StaticGraph;

fn main() {
    let input: &str = include_str!("../data/06.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!(
        "Part 2: {} ({:?})",
        part2_again(input, (47.0, 30.0), (29.0, 59.0), (56.0, 35.0), 2026),
        now.elapsed()
    );
}

fn make_graph(input: &str) -> StaticGraph<usize> {
    let mut graph = StaticGraph::<usize>::new();
    for line in input.lines() {
        let start: usize = line.split("-").nth(0).unwrap().parse().unwrap();
        graph = graph.add_undirected_edges(
            line.split("-")
                .nth(1)
                .unwrap()
                .split(",")
                .map(|end| (start, end.parse().unwrap())),
        );
    }
    graph
}
fn part1(input: &str) -> usize {
    let mut graph = make_graph(input);

    while graph.nodes_set.len() != 1 {
        // Determine which lights are on the edge of the grid
        let edges = graph
            .nodes_set
            .iter()
            .filter(|light| graph.adjacency_lists.get(light).unwrap().len() <= 3)
            .copied()
            .collect::<Vec<_>>();

        // Remove all edges lights from the graph
        for node in edges {
            graph.nodes_set.remove(&node);
            graph.adjacency_lists.remove(&node);
            for list in graph.adjacency_lists.iter_mut() {
                list.1.remove(&node);
            }
        }
    }
    graph.nodes_set.iter().nth(0).unwrap().clone()
}

fn part2(
    input: &str,
    coord1: (f64, f64),
    coord2: (f64, f64),
    coord3: (f64, f64),
    light_id: usize,
) -> String {
    let graph = make_graph(input);
    let mut degloved_nodes = HashSet::<usize>::new();
    let mut glove_layers: Vec<HashSet<usize>> = vec![];

    // DEGLOVING PROCESS
    while degloved_nodes.len() != graph.nodes_set.len() - 1 {
        // Determine which lights are on the edge of the grid
        let edges = graph
            .nodes_set
            .iter()
            .filter(|light| {
                graph
                    .adjacency_lists
                    .get(light)
                    .unwrap()
                    .iter()
                    .filter(|x| !degloved_nodes.contains(x.0))
                    .count()
                    <= 3
            })
            .copied()
            .collect::<HashSet<_>>();

        // Remove all edges lights from the graph
        degloved_nodes.extend(edges.iter());
        glove_layers.push(edges);
    }
    glove_layers.reverse();
    let mut layer_orders: Vec<Vec<usize>> = vec![vec![*graph
        .nodes_set
        .difference(&degloved_nodes)
        .nth(0)
        .unwrap()]];
    for glove_id in 0..glove_layers.len() {
        let layer_id = layer_orders.len();
        let layer_len = 8 * layer_id;
        layer_orders.push(vec![]);
        let neighbors_of_below = graph
            .adjacency_lists
            .get(&layer_orders[layer_id - 1][0])
            .unwrap();
        layer_orders[layer_id].push(
            *neighbors_of_below
                .iter()
                .filter(|x| glove_layers[glove_id].contains(x.0))
                .nth(0)
                .unwrap()
                .0,
        );
        dbg!(&layer_orders);
        for x in 1..layer_len {
            //let intersect = glove_layers[glove_id]
            //    .iter()
            //    .filter(|x| neighbors_of_below.contains_key(x))
            //    .copied()
            //    .collect::<Vec<usize>>();
            //// Corner case
            //if intersect.len() != 1 || layer_id == 1 {
            let before = graph
                .adjacency_lists
                .get(&layer_orders[layer_id][x - 1])
                .unwrap();
            let adjacents = glove_layers[glove_id]
                .iter()
                .filter(|y| before.contains_key(y))
                .copied()
                .collect::<Vec<usize>>();
            dbg!(&adjacents);
            if layer_orders[layer_id].contains(&adjacents[0]) {
                layer_orders[layer_id].push(adjacents[1]);
            } else {
                layer_orders[layer_id].push(adjacents[0]);
            }
            //}
            //// Along edge, just follow normal ordering procedure
            //else {
            //    below_id += 1;
            //    layer_orders[layer_id].push(intersect[0]);
            //}
        }
    }
    //dbg!(&layer_orders);
    let mut unit_grid_map = HashMap::<usize, (i32, i32)>::new();
    unit_grid_map.insert(*graph.nodes_set.iter().nth(0).unwrap(), (0, 0));
    for layer in 0i32..(layer_orders.len() as i32) {
        for x in 0..(layer_orders[layer as usize].len() as i32) {
            let pos = if x <= layer {
                (x, -layer)
            } else if x < layer * 3 {
                (layer, x - layer)
            } else if x < layer * 5 {
                (layer - x, layer)
            } else if x < layer * 7 {
                (-layer, layer - x)
            } else {
                (layer - x, -layer)
            };
            unit_grid_map.insert(layer_orders[layer as usize][x as usize], pos);
        }
    }
    //dbg!(&unit_grid_map);
    format!("0")
}
fn part2_again(
    input: &str,
    coord1: (f64, f64),
    coord2: (f64, f64),
    coord3: (f64, f64),
    light_id: usize,
) -> String {
    let graph = make_graph(input);
    let corner = *graph
        .adjacency_lists
        .iter()
        .find(|v| v.1.len() == 2)
        .unwrap()
        .0;
    let mut rows = vec![vec![corner]];
    let mut current_id = corner;
    let mut row_id = 0;
    let mut row_width = 1000;
    let mut visited = HashSet::new();
    visited.insert(corner);

    for _ in 1..graph.nodes_set.len() {
        let next = graph
            .adjacency_lists
            .get(&current_id)
            .unwrap()
            .iter()
            .filter(|x| !visited.contains(x.0))
            .map(|x| {
                (
                    graph
                        .adjacency_lists
                        .get(x.0)
                        .unwrap()
                        .iter()
                        .filter(|x| visited.contains(x.0))
                        .count(),
                    graph.adjacency_lists.get(x.0).unwrap().len(),
                    *x.0,
                )
            })
            .max_by_key(|x| x.0 * 6 - x.1)
            .unwrap();
        current_id = next.2;
        visited.insert(current_id);
        rows[row_id].push(current_id);
        // If we meet opposite corner, determine row_width
        if next.1 == 2 && row_id == 0 {
            row_width = rows[0].len();
        }
        if rows[row_id].len() == row_width {
            row_id += 1;
            rows.push(vec![]);
        }
        if next.1 - next.0 == 0 {
            break;
        }
    }
    for x in 0..rows.len() {
        if x % 2 == 1 {
            rows[x].reverse();
        }
    }
    dbg!(&rows);
    let mut coordinates: HashMap<usize, (f64, f64)> = HashMap::new();
    for row in 0..rows.len() {
        for x in 0..rows[row].len() {
            coordinates.insert(rows[row][x], (x as f64, row as f64));
        }
    }
    dbg!(coordinates.get(&1));
    dbg!(coordinates.get(&2));
    dbg!(coordinates.get(&3));
    dbg!(coordinates.get(&light_id));
    let one_pos = coordinates.get(&1).unwrap().clone();
    let two_pos = coordinates.get(&2).unwrap().clone();
    let src = (two_pos.0 - one_pos.0, two_pos.1 - one_pos.1);
    let dst = (coord2.0 - coord1.0, coord2.1 - coord1.1);
    let dot = src.0 * dst.0 + src.1 * dst.1;
    let cross = -src.1 * dst.0 + src.0 * dst.1;
    let mag = 1.0 / (src.0 * src.0 + src.1 * src.1);
    let a = dot * mag;
    let b = cross * mag;
    coordinates = coordinates
        .iter()
        .map(|(name, (x, y))| {
            let dx = x - one_pos.0;
            let dy = y - one_pos.1;
            (
                *name,
                ((coord1.0 + dx * a - dy * b), (coord1.1 + dx * b + dy * a)),
            )
        })
        .collect();
    dbg!(coordinates.get(&1));
    dbg!(coordinates.get(&2));
    dbg!(coordinates.get(&3));
    dbg!(coordinates.get(&light_id));
    let p3 = coordinates.get(&3).unwrap();
    if (p3.0 - coord3.0).hypot(p3.1 - coord3.1) > 1e-6 {
        let len = dst.0.hypot(dst.1);
        let (ux, uy) = (dst.0 / len, dst.1 / len);

        coordinates = coordinates
            .into_iter()
            .map(|(name, (x, y))| {
                let (dx, dy) = (x - coord1.0, y - coord1.1);
                let proj = 2.0 * (dx * ux + dy * uy);
                (name, (coord1.0 + proj * ux - dx, coord1.1 + proj * uy - dy))
            })
            .collect();
    }
    dbg!(coordinates.get(&1));
    dbg!(coordinates.get(&2));
    dbg!(coordinates.get(&3));
    dbg!(coordinates.get(&light_id));
    let out = coordinates.get(&light_id).unwrap();
    format!("{},{}", out.0.round(), out.1.round())
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    assert_eq!(part1(input), 6);
    assert_eq!(
        part2_again(input, (11.0, 20.0), (10.0, 22.0), (12.0, 20.0), 7),
        format!("12,22")
    );
}
