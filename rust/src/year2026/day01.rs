use std::{collections::HashMap, fs};

fn parse_input(path: &str) -> Vec<u32> {
    fs::read_to_string(path)
        .expect("Could not read input file")
        .lines()
        .map(|line| line.parse().expect("Could not parse IDs"))
        .collect()
}

fn count_occurrences(ids: &Vec<u32>) -> HashMap<u32, usize> {
    let mut hash_map = HashMap::new();

    for id in ids {
        hash_map
            .entry(*id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    hash_map
}

pub fn solve() {
    let ids = parse_input("../data/2026/day01.txt");
    let map = count_occurrences(&ids);

    let mut buckets = vec![Vec::new(); ids.len()];

    for (id, frequency) in map {
        buckets[frequency - 1].push(id);
    }

    println!("Day 1");

    println!(
        "Part 1: {}",
        buckets.iter().flatten().rev().take(3).product::<u32>()
    );

    println!(
        "Part 2: {}",
        buckets.iter().flatten().take(3).product::<u32>()
    );
}
