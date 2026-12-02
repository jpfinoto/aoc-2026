use aoc_toolkit::prelude::*;
use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

pub struct Input {
    instructions: Vec<Waypoint>,
}

impl TryFrom<char> for Waypoint {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err("Invalid waypoint"),
        }
    }
}

impl Waypoint {
    fn index(&self) -> usize {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }

    fn total() -> usize {
        6
    }

    fn optimal_index(&self) -> usize {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 5,
            Waypoint::Yellow => 4,
            Waypoint::Green => 3,
            Waypoint::Blue => 2,
            Waypoint::Violet => 1,
        }
    }
}

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    input
        .get_raw()
        .trim()
        .chars()
        .map(Waypoint::try_from)
        .collect::<Result<Vec<Waypoint>, _>>()
        .map(|instructions| Input { instructions })
        .unwrap()
}

#[solution(day = 2, part = 1)]
fn solve_part_1(input: Input) -> i64 {
    input
        .instructions
        .into_iter()
        .fold(0, |acc, next| acc + distance_to_next_waypoint(acc, next)) as i64
}

#[solution(day = 2, part = 2)]
fn solve_part_2(input: Input) -> i64 {
    let optional_waypoints = input
        .instructions
        .into_iter()
        .sorted_by_key(|waypoint| waypoint.optimal_index());

    optional_waypoints
        .into_iter()
        .fold(0, |acc, next| acc + distance_to_next_waypoint(acc, next)) as i64
}

fn distance_to_next_waypoint(current_pos: usize, next_waypoint: Waypoint) -> usize {
    let index_in_pattern = current_pos % Waypoint::total();

    if index_in_pattern == next_waypoint.index() {
        return Waypoint::total();
    }

    let next_index = next_waypoint.index();

    let distance = Waypoint::total() - index_in_pattern + next_index;
    distance % Waypoint::total()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        aoc_test!(2, 1, 16, "obbvb");
        aoc_test!(2, 1, 11, "roygbv");
        aoc_test!(2, 1, 30, "vbgyor");
        aoc_test!(2, 1, 35, "vvvvvv");
    }

    #[test]
    fn test_part_2() {
        aoc_test!(2, 2, 32, "rybryb");
        aoc_test!(2, 2, 33, "vrvbvg");
        aoc_test!(2, 2, 55, "groovyyoyo");
        aoc_test!(2, 2, 103, "roygbvroygbvroygbv");
    }
}
