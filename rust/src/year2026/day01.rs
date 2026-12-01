use std::{collections::HashMap, fs};

fn parse_input(path: &str) -> Vec<i32> {
    fs::read_to_string(path)
        .expect("Could not read input file")
        .lines()
        .map(|line| line.parse().expect("Could not parse IDs"))
        .collect()
}

fn count_occurrences(ids: &Vec<i32>) -> HashMap<i32, usize> {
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
    let ids = parse_input("../../../data/2026/day01.txt");
    let map = count_occurrences(&ids);

    let mut entries: Vec<(&i32, &usize)> = map.iter().collect();
    entries.sort_by_key(|entry| entry.1);

    println!("Day 01");

    println!(
        "Part 1: {}",
        entries
            .iter()
            .map(|x| *x.0)
            .rev()
            .take(3)
            .fold(1, i32::strict_mul)
    );

    println!(
        "Part 2: {}",
        entries
            .iter()
            .map(|x| *x.0)
            .take(3)
            .fold(1, i32::strict_mul)
    );
}
