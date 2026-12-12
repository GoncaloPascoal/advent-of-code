use std::{collections::HashMap, fs};

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from(c: char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Invalid character: {}", c),
        }
    }

    fn distance(&self, color: &Color) -> i32 {
        let difference = *self as i32 - *color as i32;

        if difference < 0 {
            -difference
        } else {
            6 - difference
        }
    }
}

fn parse_input(path: &str) -> Vec<Color> {
    let input = fs::read_to_string(path).expect("Could not read input file");
    parse_program(input.trim_end())
}

fn parse_program(s: &str) -> Vec<Color> {
    s.chars().map(Color::from).collect()
}

fn distance(program: &Vec<Color>) -> i32 {
    let mut current_color = Color::Red;
    let mut distance = 0;

    for color in program.iter() {
        distance += current_color.distance(color);
        current_color = *color;
    }

    distance
}

fn max_distance(program: &Vec<Color>) -> i32 {
    let mut color_count = HashMap::new();

    for color in program {
        color_count
            .entry(color)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut current_color = Color::Red;
    let mut max_distance = 0;

    for color in [
        Color::Red,
        Color::Violet,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Orange,
    ] {
        if let Some(count) = color_count.get(&color) {
            max_distance += current_color.distance(&color) + (count - 1) * 6;
            current_color = color;
        }
    }

    max_distance
}

pub fn solve() {
    let program = parse_input("../data/2026/day02.txt");

    println!("Day 2");

    println!("Part 1: {}", distance(&program));
    println!("Part 2: {}", max_distance(&program));
}
