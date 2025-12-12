// Started at 10:36:30

use std::collections::{HashMap, VecDeque};

use aoc25::StaticGraph;

fn main() {
    let input: &str = include_str!("../data/11.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let mut map: HashMap<&str, usize> = HashMap::new();
    let mut graph = StaticGraph::<&str>::new();
    for line in input.lines() {
        let name = line.split(":").nth(0).unwrap();
        let outputs = line
            .split(": ")
            .nth(1)
            .unwrap()
            .split(" ")
            .collect::<Vec<&str>>();
        graph = graph.add_directed_weighted_edges(outputs.iter().map(|v| (name, *v, 1)));
        graph = graph.add_directed_weighted_edges(outputs.iter().map(|v| (*v, name, 2)));
    }
    let mut to_explore = VecDeque::from_iter(
        graph.adjacency_lists["you"]
            .iter()
            .filter(|(_, v)| **v == 1)
            .map(|(a, b)| *a),
    );
    for node in graph.nodes_set.iter() {
        if graph.adjacency_lists[node]
            .iter()
            .filter(|(_, v)| **v == 2)
            .count()
            == 0
        {
            to_explore.push_front(node);
        }
    }
    map.insert("you", 1);
    'pop: while let Some(node) = to_explore.pop_front() {
        if map.contains_key(node) {
            continue;
        }
        let mut total_paths = 0;
        for (conn, _) in graph.adjacency_lists[node]
            .iter()
            .filter(|(_, val)| **val == 2)
        {
            if !map.contains_key(conn) {
                continue 'pop;
            }
            total_paths += map[conn];
        }
        map.insert(node, total_paths);
        if node == "out" {
            return total_paths;
        }
        for (connection, _) in graph.adjacency_lists[node]
            .iter()
            .filter(|(_, val)| **val == 1)
        {
            to_explore.push_back(connection);
        }
    }
    return 0;
}

fn part2(input: &str) -> usize {
    let mut map: HashMap<String, usize> = HashMap::new();
    let mut graph = StaticGraph::<String>::new();
    let mut edges_list: Vec<(String, String)> = vec![];
    for line in input.lines() {
        let name = line.split(":").nth(0).unwrap();
        let outputs = line
            .split(": ")
            .nth(1)
            .unwrap()
            .split(" ")
            .collect::<Vec<&str>>();
        if name == "dac" {
            edges_list.extend(
                outputs
                    .iter()
                    .map(|v| ("dac".to_string(), format!("dac_{}", v))),
            );
            edges_list.extend(
                outputs
                    .iter()
                    .map(|v| ("fft_dac".to_string(), format!("dac_fft_{}", v))),
            );
        } else if name == "fft" {
            edges_list.extend(
                outputs
                    .iter()
                    .map(|v| ("fft".to_string(), format!("fft_{}", v))),
            );
            edges_list.extend(
                outputs
                    .iter()
                    .map(|v| ("dac_fft".to_string(), format!("dac_fft_{}", v))),
            );
        } else {
            edges_list.extend(outputs.iter().map(|v| (name.to_string(), v.to_string())));
            edges_list.extend(
                outputs
                    .iter()
                    .map(|v| (format!("dac_{}", name), format!("dac_{}", v))),
            );
            edges_list.extend(
                outputs
                    .iter()
                    .map(|v| (format!("fft_{}", name), format!("fft_{}", v))),
            );
            edges_list.extend(
                outputs
                    .iter()
                    .map(|v| (format!("dac_fft_{}", name), format!("dac_fft_{}", v))),
            );
        }
    }
    graph = graph
        .add_directed_weighted_edges(edges_list.iter().map(|(a, b)| (a.clone(), b.clone(), 1)));
    graph = graph
        .add_directed_weighted_edges(edges_list.iter().map(|(a, b)| (b.clone(), a.clone(), 2)));
    let mut to_explore = VecDeque::from_iter(
        graph.adjacency_lists["svr"]
            .iter()
            .filter(|(_, v)| **v == 1)
            .map(|(a, b)| a.clone()),
    );
    for node in graph.nodes_set.iter() {
        if graph.adjacency_lists[node]
            .iter()
            .filter(|(_, v)| **v == 2)
            .count()
            == 0
        {
            to_explore.push_front(node.clone());
        }
    }
    map.insert("svr".to_string(), 1);
    'pop: while let Some(node) = to_explore.pop_front() {
        if map.contains_key(&node) {
            continue;
        }
        let mut total_paths = 0;
        for (conn, _) in graph.adjacency_lists[&node]
            .iter()
            .filter(|(_, val)| **val == 2)
        {
            if !map.contains_key(conn) {
                continue 'pop;
            }
            total_paths += map[conn];
        }
        map.insert(node.clone(), total_paths);
        if node == "dac_fft_out" {
            return total_paths;
        }
        for (connection, _) in graph.adjacency_lists[&node]
            .iter()
            .filter(|(_, val)| **val == 1)
        {
            to_explore.push_back(connection.to_string());
        }
    }
    return 0;
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";
    assert_eq!(part1(input), 5);
    assert_eq!(
        part1(
            "xxx: aaa
aaa: you hhh
you: bbb ccc
bbb: out
ccc: out"
        ),
        2
    );
    assert_eq!(
        part2(
            "svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out"
        ),
        2
    );
}
