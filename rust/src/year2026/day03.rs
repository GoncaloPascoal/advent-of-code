use std::fs;

enum Tile {
    Ground,
    Tree,
}

impl Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Ground,
            '#' => Tile::Tree,
            _ => panic!("Invalid tile: {}", c),
        }
    }
}

fn parse_input(path: &str) -> Vec<Vec<Tile>> {
    fs::read_to_string(path)
        .expect("Could not read input file")
        .lines()
        .map(|line| line.chars().map(Tile::from).collect())
        .collect()
}

fn is_square(corners: [&Tile; 4]) -> bool {
    corners.iter().all(|tile| matches!(tile, Tile::Tree))
}

pub fn solve() {
    let grid = parse_input("../data/2026/day03.txt");

    let mut square_count = 0;
    let mut rotated_square_count = 0;

    for (row_idx, row) in grid.iter().enumerate() {
        for (column_idx, _) in row.iter().enumerate() {
            let max_offset = usize::min(row.len() - column_idx, grid.len() - row_idx) - 1;

            for offset in 1..=max_offset {
                for rotation_offset in 0..offset {
                    let corners = [
                        &grid[row_idx][column_idx + rotation_offset],
                        &grid[row_idx + offset - rotation_offset][column_idx],
                        &grid[row_idx + rotation_offset][column_idx + offset],
                        &grid[row_idx + offset][column_idx + offset - rotation_offset],
                    ];

                    if is_square(corners) {
                        if rotation_offset == 0 {
                            square_count += 1;
                        }

                        rotated_square_count += 1;
                    }
                }
            }
        }
    }

    println!("Day 03");

    println!("Part 1: {}", square_count);
    println!("Part 2: {}", rotated_square_count);
}
