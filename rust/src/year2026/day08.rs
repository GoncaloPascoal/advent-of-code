use std::fs;

#[derive(Debug)]
struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

fn parse_input(path: &str) -> Parameters {
    let contents = fs::read_to_string(path).expect("Could not read input file");

    let values: Vec<&str> = contents
        .lines()
        .map(|line| line.split_once(':').expect("Invalid file format").1.trim())
        .collect();

    let seed = values[0].to_owned();
    let start = values[1].parse::<usize>().expect("Could not parse start") - 1;
    let length = values[2].parse::<usize>().expect("Could not parse length");

    Parameters {
        seed,
        start,
        length,
    }
}

fn triangular_number(n: usize) -> usize {
    (n + 1) * n / 2
}

pub fn solve() {
    const OFFSET: usize = 100_000_000_000_000;

    let parameters = parse_input("../data/2026/day08.txt");

    let true_start = parameters.start + OFFSET;
    let true_end = true_start + parameters.length;
    let true_seed_additional_length = true_end - parameters.seed.len();

    let true_iterations =
        ((-1.0 + (1.0 + 8.0 * true_seed_additional_length as f64).sqrt()) / 2.0).ceil() as usize;

    let minimum_length_standard = parameters.start + parameters.length;
    let minimum_length_projection = 2 * true_iterations - 1;

    let minimum_length = minimum_length_standard.max(minimum_length_projection);

    let mut seed = parameters.seed.clone();
    let mut iteration = 1;

    while seed.len() < minimum_length {
        let slice_start = iteration - 1;
        let slice_end = slice_start + iteration;

        let slice: String = seed[slice_start..slice_end].chars().rev().collect();

        seed.push_str(&slice);

        iteration += 1;
    }

    let projection_start = true_iterations - 1;
    let projection_end = projection_start + true_iterations;

    let projection_true_start = parameters.seed.len() + triangular_number(projection_start);

    let projection_offset = true_start - projection_true_start;

    let projection: String = seed[projection_start..projection_end]
        .chars()
        .rev()
        .collect();

    println!("Day 8");

    println!(
        "Part 1: {}",
        &seed[parameters.start..parameters.start + parameters.length]
    );

    println!(
        "Part 2: {}",
        &projection[projection_offset..projection_offset + parameters.length]
    );
}
