use std::{collections::HashMap, fs, vec};

use regex::regex;

enum Instruction {
    Coordinates {
        id: String,
        coordinates: (i32, i32),
    },
    Offset {
        id: String,
        offset: (i32, i32),
        other_id: String,
    },
    Between {
        id: String,
        id_1: String,
        id_2: String,
    },
}

impl Instruction {
    fn ids(&self) -> Vec<&str> {
        match self {
            Self::Coordinates { id, .. } => vec![id],
            Self::Offset { id, other_id, .. } => vec![id, other_id],
            Self::Between { id, id_1, id_2 } => vec![id, id_1, id_2],
        }
    }
}

impl TryFrom<&str> for Instruction {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let (id, rest) = value.split_once(' ').ok_or("Could not parse ID")?;

        if let Some(captures) = regex!(r"^is at (?<x>\d+),(?<y>\d+)$").captures(rest) {
            let x = captures["x"].parse().unwrap();
            let y = captures["y"].parse().unwrap();

            Ok(Self::Coordinates {
                id: id.to_owned(),
                coordinates: (x, y),
            })
        } else if let Some(captures) =
            regex!(r"^is (?<x>[+-]\d+),(?<y>[+-]\d+) from (?<id>[A-Z]+)$").captures(rest)
        {
            let x = captures["x"].parse().unwrap();
            let y = captures["y"].parse().unwrap();
            let other_id = &captures["id"];

            Ok(Self::Offset {
                id: id.to_owned(),
                offset: (x, y),
                other_id: other_id.to_owned(),
            })
        } else if let Some(captures) = regex!(r"^is between ([A-Z]+) and ([A-Z]+)$").captures(rest)
        {
            let id_1 = &captures[1];
            let id_2 = &captures[2];

            Ok(Self::Between {
                id: id.to_owned(),
                id_1: id_1.to_owned(),
                id_2: id_2.to_owned(),
            })
        } else {
            Err("Invalid string representation of instruction")
        }
    }
}

fn parse_input(path: &str) -> Vec<Instruction> {
    fs::read_to_string(path)
        .expect("Could not read input file")
        .lines()
        .map(|line| Instruction::try_from(line).expect("Could not parse instruction"))
        .collect()
}

fn gaussian_elimination(matrix: &mut Vec<Vec<f64>>) {
    let row_count = matrix.len();
    let column_count = matrix[0].len();

    let mut row_index = 0;
    let mut column_index = 0;

    while row_index < row_count && column_index < column_count {
        let pivot_row_index = (row_index..row_count)
            .max_by(|&a, &b| {
                matrix[a][column_index]
                    .abs()
                    .total_cmp(&matrix[b][column_index].abs())
            })
            .unwrap();

        let pivot = matrix[pivot_row_index][column_index];

        if pivot != 0.0 {
            matrix.swap(row_index, pivot_row_index);

            for j in column_index..column_count {
                matrix[row_index][j] /= pivot;
            }

            for i in 0..row_count {
                if i == row_index {
                    continue;
                }

                let factor = matrix[i][column_index] / matrix[row_index][column_index];

                matrix[i][column_index] = 0.0;

                for j in column_index + 1..column_count {
                    matrix[i][j] -= factor * matrix[row_index][j];
                }
            }

            row_index += 1;
        }

        column_index += 1;
    }
}

fn find_solution(matrix: &Vec<Vec<f64>>, index: usize) -> Option<i32> {
    matrix
        .iter()
        .find(|row| {
            row[index] == 1.0
                && row[index + 1..row.len() - 1]
                    .iter()
                    .all(|&value| value == 0.0)
        })
        .map(|row| row[row.len() - 1] as i32)
}

pub fn solve() {
    let instructions = parse_input("../data/2026/day07.txt");
    let instruction_count = instructions.len();

    let mut location_count = 0;
    let mut index_map = HashMap::new();

    let add_location = |id: &str| {
        if index_map.contains_key(id) {
            return;
        }

        index_map.insert(id.to_owned(), location_count);
        location_count += 1;
    };

    instructions
        .iter()
        .flat_map(|instruction| instruction.ids())
        .for_each(add_location);

    let mut x_matrix = Vec::with_capacity(instruction_count);
    let mut y_matrix = Vec::with_capacity(instruction_count);

    for instruction in instructions.iter() {
        let mut x_row = vec![0.0; location_count + 1];
        let mut y_row = vec![0.0; location_count + 1];

        match instruction {
            Instruction::Coordinates {
                id,
                coordinates: (x, y),
            } => {
                x_row[index_map[id]] = 1.0;
                y_row[index_map[id]] = 1.0;

                x_row[location_count] = (*x).into();
                y_row[location_count] = (*y).into();
            }
            Instruction::Offset {
                id,
                offset: (x_offset, y_offset),
                other_id,
            } => {
                x_row[index_map[id]] = 1.0;
                x_row[index_map[other_id]] = -1.0;

                y_row[index_map[id]] = 1.0;
                y_row[index_map[other_id]] = -1.0;

                x_row[location_count] = (*x_offset).into();
                y_row[location_count] = (*y_offset).into();
            }
            Instruction::Between { id, id_1, id_2 } => {
                x_row[index_map[id]] = 1.0;
                x_row[index_map[id_1]] = -0.5;
                x_row[index_map[id_2]] = -0.5;

                y_row[index_map[id]] = 1.0;
                y_row[index_map[id_1]] = -0.5;
                y_row[index_map[id_2]] = -0.5;

                x_row[location_count] = 0.0;
                y_row[location_count] = 0.0;
            }
        }

        x_matrix.push(x_row);
        y_matrix.push(y_row);
    }

    gaussian_elimination(&mut x_matrix);
    gaussian_elimination(&mut y_matrix);

    let find_coordinates = |id: &str| {
        let index = index_map[id];

        let x = find_solution(&x_matrix, index).unwrap();
        let y = find_solution(&y_matrix, index).unwrap();

        (x, y)
    };

    println!("Day 7");

    println!("Part 1: {:?}", find_coordinates("SHOVEL"));
    println!("Part 2: {:?}", find_coordinates("X"));
}
