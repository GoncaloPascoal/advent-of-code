use regex::regex;
use std::{collections::HashSet, fs};

enum Operation {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Operation {
    fn from(s: &str) -> Self {
        if let Some(captures) = regex!(r"^\[(?<op>[\/\*])?(?<digit>\d)\]$").captures(s) {
            let digit = captures["digit"].parse().unwrap();

            match captures.name("op").map(|m| m.as_str()) {
                Some("*") => Self::Multiply(digit),
                Some("/") => Self::Divide(digit),
                None => Self::Append(digit),
                _ => unreachable!(),
            }
        } else if let Some(captures) = regex!(r"^\[(\d)->(\d)\]$").captures(s) {
            Self::Replace(captures[1].parse().unwrap(), captures[2].parse().unwrap())
        } else if s == "[oct]" {
            Self::Octal
        } else if s == "[bksp]" {
            Self::Backspace
        } else {
            panic!("Could not parse operation")
        }
    }

    fn apply(&self, value: u32) -> u32 {
        match self {
            Self::Append(digit) => value * 10 + digit,
            Self::Multiply(digit) => value * digit,
            Self::Divide(digit) => value / digit,
            Self::Replace(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Self::Octal => format!("{:o}", value).parse().unwrap(),
            Self::Backspace => value / 10,
        }
    }
}

fn parse_input(path: &str) -> Vec<Operation> {
    fs::read_to_string(path)
        .expect("Could not parse input file")
        .split_whitespace()
        .map(Operation::from)
        .collect()
}

fn count_numbers_part_1(
    numbers: &mut HashSet<u32>,
    operations: &Vec<Operation>,
    number: u32,
    depth: u32,
) {
    numbers.insert(number);

    if depth == 3 {
        return;
    }

    for operation in operations {
        count_numbers_part_1(numbers, operations, operation.apply(number), depth + 1);
    }
}

fn count_numbers_part_2(numbers: &mut HashSet<u32>, operations: &Vec<Operation>, number: u32) {
    if numbers.contains(&number) {
        return;
    }

    numbers.insert(number);

    for operation in operations {
        let new_number = operation.apply(number);

        if new_number < 10_000 {
            count_numbers_part_2(numbers, operations, new_number);
        }
    }
}

pub fn solve() {
    let operations = parse_input("../data/2026/day05.txt");

    let mut numbers = HashSet::new();
    count_numbers_part_1(&mut numbers, &operations, 0, 0);

    println!("Day 5");

    println!("Part 1: {}", numbers.iter().sum::<u32>());

    numbers.clear();
    count_numbers_part_2(&mut numbers, &operations, 0);

    println!("Part 2: {}", numbers.iter().sum::<u32>());
}
