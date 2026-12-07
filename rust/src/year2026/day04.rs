use std::fs;

fn parse_input(path: &str) -> Vec<Vec<char>> {
    fs::read_to_string(path)
        .expect("Could not read input file")
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn minimum_instructions(barcode: &Vec<char>) -> usize {
    (1..barcode.len())
        .find(|&instruction_count| {
            let mut instruction_set = vec!['?'; instruction_count];

            for chunk in barcode.chunks(instruction_count) {
                for (idx, &c) in chunk.iter().enumerate().filter(|&(_, &c)| c != '?') {
                    let instruction = &mut instruction_set[idx];

                    if *instruction == '?' {
                        *instruction = c;
                    } else if *instruction != c {
                        return false;
                    }
                }
            }

            true
        })
        .unwrap_or(barcode.len())
}

pub fn solve() {
    let barcodes = parse_input("../data/2026/day04.txt");
    let flattened_barcode: Vec<char> = barcodes.iter().flatten().copied().collect();

    println!("Day 4");

    println!(
        "Part 1: {}",
        barcodes.iter().map(minimum_instructions).sum::<usize>()
    );

    println!("Part 2: {}", minimum_instructions(&flattened_barcode));
}
