use std::{
    collections::HashSet,
    fmt::{self, Debug},
    fs,
};

use Direction::*;
use itertools::Itertools;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn opposite(&self) -> Direction {
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}

enum Connection {
    UpDown,
    LeftRight,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Connection {
    fn try_from(a: Direction, b: Direction) -> Result<Self, &'static str> {
        match (a, b) {
            (Up, Down) | (Down, Up) => Ok(Self::UpDown),
            (Left, Right) | (Right, Left) => Ok(Self::LeftRight),
            (Down, Right) | (Right, Down) => Ok(Self::DownRight),
            (Down, Left) | (Left, Down) => Ok(Self::DownLeft),
            (Up, Right) | (Right, Up) => Ok(Self::UpRight),
            (Up, Left) | (Left, Up) => Ok(Self::UpLeft),
            _ => Err("Directions must be different"),
        }
    }

    fn directions(&self) -> [Direction; 2] {
        match self {
            Self::UpDown => [Up, Down],
            Self::LeftRight => [Left, Right],
            Self::DownRight => [Down, Right],
            Self::DownLeft => [Down, Left],
            Self::UpRight => [Up, Right],
            Self::UpLeft => [Up, Left],
        }
    }

    fn has_direction(&self, direction: Direction) -> bool {
        self.directions().contains(&direction)
    }

    fn base_print_time(&self) -> u64 {
        match self {
            Self::UpDown => 2,
            Self::LeftRight => 3,
            Self::DownRight => 5,
            Self::DownLeft => 7,
            Self::UpRight => 11,
            Self::UpLeft => 13,
        }
    }
}

enum Tile {
    Obstacle,
    DamagedTrace,
    Trace(Connection),
}

impl TryFrom<char> for Tile {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstacle),
            '.' => Ok(Self::DamagedTrace),
            '|' => Ok(Self::Trace(Connection::UpDown)),
            '-' => Ok(Self::Trace(Connection::LeftRight)),
            'F' => Ok(Self::Trace(Connection::DownRight)),
            '7' => Ok(Self::Trace(Connection::DownLeft)),
            'L' => Ok(Self::Trace(Connection::UpRight)),
            'J' => Ok(Self::Trace(Connection::UpLeft)),
            _ => Err("Invalid character"),
        }
    }
}

impl Debug for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_char())
    }
}

impl Tile {
    fn can_have_direction(&self, direction: Direction) -> bool {
        match self {
            Self::Obstacle => false,
            Self::DamagedTrace => true,
            Self::Trace(connection) => connection.has_direction(direction),
        }
    }

    fn as_char(&self) -> char {
        match self {
            Self::Obstacle => '\u{2593}',
            Self::DamagedTrace => '\u{2591}',
            Self::Trace(Connection::UpDown) => '\u{2502}',
            Self::Trace(Connection::LeftRight) => '\u{2500}',
            Self::Trace(Connection::DownRight) => '\u{250C}',
            Self::Trace(Connection::DownLeft) => '\u{2510}',
            Self::Trace(Connection::UpRight) => '\u{2514}',
            Self::Trace(Connection::UpLeft) => '\u{2518}',
        }
    }

    fn has_direction(&self, direction: Direction) -> bool {
        match self {
            Self::Trace(connection) => connection.has_direction(direction),
            _ => false,
        }
    }

    fn base_print_time(&self) -> u64 {
        match self {
            Self::Trace(connection) => connection.base_print_time(),
            _ => 0,
        }
    }
}

fn parse_input(path: &str) -> Vec<Vec<Tile>> {
    fs::read_to_string(path)
        .expect("Could not read input file")
        .lines()
        .map(|line| line.chars().map(|c| Tile::try_from(c).unwrap()).collect())
        .collect()
}

struct ConnectionAnalysis {
    required_connections: HashSet<Direction>,
    possible_connections: HashSet<Direction>,
}

fn analyze_connections(mainboard: &Vec<Vec<Tile>>, i: usize, j: usize) -> ConnectionAnalysis {
    let mut required_connections = HashSet::new();
    let mut possible_connections = HashSet::from([Up, Down, Left, Right]);

    let up_neighbor = i
        .checked_sub(1)
        .and_then(|index| mainboard.get(index))
        .map(|row| &row[j]);
    let down_neighbor = mainboard.get(i + 1).map(|row| &row[j]);
    let left_neighbor = j.checked_sub(1).and_then(|index| mainboard[i].get(index));
    let right_neighbor = mainboard[i].get(j + 1);

    for (direction, neighbor) in [
        (Up, up_neighbor),
        (Down, down_neighbor),
        (Left, left_neighbor),
        (Right, right_neighbor),
    ] {
        if let Some(neighbor) = neighbor {
            let opposite_direction = direction.opposite();

            if !neighbor.can_have_direction(opposite_direction) {
                possible_connections.remove(&direction);
            } else if neighbor.has_direction(opposite_direction) {
                required_connections.insert(direction);
            }
        } else {
            possible_connections.remove(&direction);
        }
    }

    ConnectionAnalysis {
        required_connections,
        possible_connections,
    }
}

fn print_time(mainboard: &Vec<Vec<Tile>>) -> u64 {
    let mut print_time = 0;

    for (i, row) in mainboard.iter().enumerate() {
        for (j, tile) in row.iter().enumerate() {
            let position_factor = (1 + i + 1000 * j) as u64;

            print_time += position_factor * tile.base_print_time();
        }
    }

    print_time
}

fn apply_direction(i: usize, j: usize, direction: Direction) -> (usize, usize) {
    match direction {
        Up => (i - 1, j),
        Down => (i + 1, j),
        Left => (i, j - 1),
        Right => (i, j + 1),
    }
}

fn has_cycle(mainboard: &Vec<Vec<Tile>>, start_coordinates: (usize, usize)) -> bool {
    let (mut i, mut j) = start_coordinates;

    let mut last_direction: Option<Direction> = None;

    loop {
        if let Tile::Trace(connection) = &mainboard[i][j] {
            let directions = connection.directions();

            let direction = if let Some(last_direction) = last_direction {
                let opposite_direction = last_direction.opposite();

                *directions
                    .iter()
                    .find(|&&direction| direction != opposite_direction)
                    .unwrap()
            } else {
                directions[0]
            };

            (i, j) = apply_direction(i, j, direction);
            last_direction = Some(direction);

            if (i, j) == start_coordinates {
                return true;
            }
        } else {
            return false;
        }
    }
}

fn repair_mainboard(
    mainboard: &mut Vec<Vec<Tile>>,
    damaged_trace_coordinates: &Vec<(usize, usize)>,
    damage_trace_index: usize,
) -> bool {
    const CONNECTION_COUNT: usize = 2;

    let (i, j) = damaged_trace_coordinates[damage_trace_index];
    let connection_analysis = analyze_connections(&mainboard, i, j);

    let required_connections: Vec<_> = connection_analysis
        .required_connections
        .iter()
        .cloned()
        .collect();

    let possible_connections: HashSet<_> = connection_analysis
        .possible_connections
        .difference(&connection_analysis.required_connections)
        .cloned()
        .collect();

    if required_connections.len() > CONNECTION_COUNT {
        return false;
    }

    let missing_connection_count = CONNECTION_COUNT - required_connections.len();

    for combination in possible_connections
        .iter()
        .combinations(missing_connection_count)
    {
        let mut connections = required_connections
            .iter()
            .chain(combination.iter().cloned())
            .cloned();

        let a = connections.next().unwrap();
        let b = connections.next().unwrap();

        mainboard[i][j] = Tile::Trace(Connection::try_from(a, b).unwrap());

        if damage_trace_index == damaged_trace_coordinates.len() - 1 {
            return true;
        } else if !has_cycle(mainboard, (i, j)) {
            if repair_mainboard(mainboard, damaged_trace_coordinates, damage_trace_index + 1) {
                return true;
            }
        }
    }

    mainboard[i][j] = Tile::DamagedTrace;

    false
}

pub fn solve() {
    let mut mainboard = parse_input("../data/2026/day09.txt");

    loop {
        let mut changed = false;

        for i in 0..mainboard.len() {
            for j in 0..mainboard[i].len() {
                if !matches!(&mainboard[i][j], Tile::DamagedTrace) {
                    continue;
                }

                let connection_analysis = analyze_connections(&mainboard, i, j);

                let required_connections: Vec<_> = connection_analysis
                    .required_connections
                    .into_iter()
                    .collect();

                let possible_connections: Vec<_> = connection_analysis
                    .possible_connections
                    .into_iter()
                    .collect();

                for candidate in [required_connections, possible_connections] {
                    if let &[a, b] = candidate.as_slice() {
                        mainboard[i][j] = Tile::Trace(Connection::try_from(a, b).unwrap());
                        changed = true;
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }

    let partially_repaired_print_time = print_time(&mainboard);

    let damaged_trace_coordinates: Vec<_> = (0..mainboard.len())
        .flat_map(|i| {
            (0..mainboard[i].len())
                .map(move |j| (i, j))
                .filter(|&(i, j)| matches!(mainboard[i][j], Tile::DamagedTrace))
        })
        .collect();

    /* 1. If at end, analyze circuit and return true if there is a continuous loop, false otherwise.
     * 2. Analyze trace.
     * 3. If possible connections < 2, return false.
     * 4. Otherwise, for each combination, set trace and recurse to next iteration.
     * 5. If recursion returns false, set next combination. If it returns true, return true.
     * 6. If all combinations are exhaused, return to damaged trace and return false.
     */

    for row in mainboard.iter() {
        println!(
            "{}",
            row.iter().map(|tile| tile.as_char()).collect::<String>()
        );
    }

    assert!(
        repair_mainboard(&mut mainboard, &damaged_trace_coordinates, 0),
        "Cannot fully repair mainboard"
    );

    for row in mainboard.iter() {
        println!(
            "{}",
            row.iter().map(|tile| tile.as_char()).collect::<String>()
        );
    }

    let fully_repaired_print_time = print_time(&mainboard);

    println!("Day 9");

    println!("Part 1: {}", partially_repaired_print_time);
    println!("Part 2: {}", fully_repaired_print_time);
}
