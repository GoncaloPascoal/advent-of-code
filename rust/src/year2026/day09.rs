use std::{
    collections::HashSet,
    fmt::{self, Debug},
    fs,
};

use Direction::*;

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

    println!("Day 9");

    println!("Part 1: {}", partially_repaired_print_time);
}
