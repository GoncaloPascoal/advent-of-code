use std::{collections::HashMap, fs};

use petgraph::{
    algo::{astar, johnson},
    graphmap::UnGraphMap,
    visit::Bfs,
};

struct Instruction {
    node: u32,
    neighbors: Vec<u32>,
}

fn parse_input(path: &str) -> Vec<Instruction> {
    fs::read_to_string(path)
        .expect("Could not read input file")
        .lines()
        .map(|line| {
            let (before, after) = line.split_once('-').expect("Could not parse instruction");

            let node = before.parse().expect("Could not parse node");
            let neighbors = after
                .split(',')
                .map(|s| s.parse().expect("Could not parse neighbor"))
                .collect();

            Instruction { node, neighbors }
        })
        .collect()
}

pub fn solve() {
    let instructions = parse_input("../data/2026/day06.txt");

    let edges: Vec<(u32, u32)> = instructions
        .iter()
        .flat_map(|instruction| {
            instruction
                .neighbors
                .iter()
                .map(|&neighbor| (instruction.node, neighbor))
        })
        .collect();

    let graph = UnGraphMap::<u32, ()>::from_edges(&edges);

    let grid_size = graph.node_count().isqrt();
    assert!(grid_size % 2 == 1, "Grid size must be odd");

    let corner_nodes: Vec<u32> = graph
        .nodes()
        .filter(|&node| graph.neighbors(node).count() == 2)
        .collect();

    let mut adjacent_corner_node = None;
    let mut opposite_corner_node = None;

    let mut first_middle_node = None;

    let astar = |start, goal| {
        astar(&graph, start, |node| node == goal, |_| 1, |_| 0)
            .expect("Could not find shortest path")
    };

    let middle = |v: Vec<u32>| v[v.len() / 2];

    for &corner_node in corner_nodes.iter().skip(1) {
        let (_, shortest_path) = astar(corner_nodes[0], corner_node);

        if shortest_path.len() == grid_size {
            if adjacent_corner_node.is_none() {
                first_middle_node = Some(middle(shortest_path));
            }

            adjacent_corner_node = Some(corner_node);
        } else {
            opposite_corner_node = Some(corner_node);
        }
    }

    let opposite_corner_node = opposite_corner_node.unwrap();
    let adjacent_corner_node = adjacent_corner_node.unwrap();

    let (_, shortest_path) = astar(opposite_corner_node, adjacent_corner_node);

    let first_middle_node = first_middle_node.unwrap();
    let second_middle_node = middle(shortest_path);

    let (_, shortest_path) = astar(first_middle_node, second_middle_node);

    let middle_node = middle(shortest_path);

    let mut coordinates_map: HashMap<u32, (i32, i32)> = HashMap::new();

    coordinates_map.insert(1, (47, 30));
    coordinates_map.insert(2, (29, 59));
    coordinates_map.insert(3, (56, 35));

    let distance_map = johnson(&graph, |_| 1).unwrap();

    let mut reference_nodes: Vec<u32> = coordinates_map.keys().copied().collect();
    let mut bfs = Bfs::new(&graph, 1);

    while let Some(node) = bfs.next(&graph) {
        if coordinates_map.contains_key(&node) {
            continue;
        }

        let (neighbor_x, neighbor_y) = graph
            .neighbors(node)
            .find(|neighbor| coordinates_map.contains_key(neighbor))
            .map(|neighbor| coordinates_map[&neighbor])
            .expect("Could not find neighbor");

        let candidates = [
            (neighbor_x + 1, neighbor_y),
            (neighbor_x - 1, neighbor_y),
            (neighbor_x, neighbor_y + 1),
            (neighbor_x, neighbor_y - 1),
        ];

        let coordinates = candidates
            .iter()
            .find(|(x, y)| {
                reference_nodes.iter().all(|&reference_node| {
                    let (reference_x, reference_y) = coordinates_map[&reference_node];
                    let distance = (reference_x - x).abs() + (reference_y - y).abs();

                    distance == distance_map[&(node, reference_node)]
                })
            })
            .expect("Could not find coordinates")
            .to_owned();

        coordinates_map.insert(node, coordinates);
        reference_nodes.push(node);
    }

    println!("Day 6");

    println!("Part 1: {}", middle_node);
    println!("Part 2: {:?}", coordinates_map[&2026]);
}
