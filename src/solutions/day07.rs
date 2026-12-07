use crate::utils::grid::XY;
use aoc_toolkit::prelude::*;
use lazy_static::lazy_static;
use regex::{Captures, Regex};
use smol_str::SmolStr;
use std::collections::HashMap;

enum Location {
    At(XY),
    Offset(XY, SmolStr),
    Between(SmolStr, SmolStr),
}

lazy_static! {
    static ref REGEX: Regex =
        Regex::new(r"^(?<name>\w+) is (?:at (?<at>.*)|between (?<between1>.*) and (?<between2>.*)|(?<offset>.*) from (?<offset_point>.*))$").unwrap();
}

pub struct Input(HashMap<SmolStr, Location>);

#[solution(day = 7, part = 1)]
fn solve_part_1(input: Input) -> i64 {
    0
}

#[solution(day = 7, part = 2)]
fn solve_part_2(input: Input) -> i64 {
    0
}

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    input
        .get_lines()
        .flat_map(|line| REGEX.captures(line))
        .map(|captures| {

        })
}

impl From<&Captures> for Location {
    fn from(value: &Captures) -> Self {
        if let Some(at) = value.name("at") {
            Location::At(at.parse().unwrap())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part_1() {
        aoc_test!(7, 1, "10185,13797", TEST_INPUT);
    }

    #[test]
    fn test_part_2() {
        aoc_test!(7, 2, 6, TEST_INPUT);
    }
}
