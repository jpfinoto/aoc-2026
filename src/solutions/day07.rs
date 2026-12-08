#![expect(unused)]
use crate::utils::grid::XY;
use aoc_toolkit::prelude::*;
use lazy_static::lazy_static;
use log::info;
use regex::{Captures, Regex};
use std::collections::HashMap;

enum Location {
    At(XY),
    Offset(XY, String),
    Between(String, String),
}

lazy_static! {
    static ref REGEX: Regex =
        Regex::new(r"^(?<name>\w+) is (?:at (?<at>.*)|between (?<between1>.*) and (?<between2>.*)|(?<offset>.*) from (?<offset_point>.*))$").unwrap();
}

pub struct Input(HashMap<String, Location>);

#[solution(day = 7, part = 1)]
fn solve_part_1(Input(map): Input) -> String {
    let p = recursive_resolve_explicit("SHOVEL", &map).expect("should have explicit solution");
    format!("{},{}", p.x, p.y)
}

#[solution(day = 7, part = 2, unsolved)]
#[expect(dead_code)]
fn solve_part_2(Input(map): Input) -> String {
    let p = solve_implicit("X", &map);

    format!("{},{}", p.x, p.y)
}

enum Solution {
    Explicit(XY),
    Implicit,
}

fn recursive_resolve_explicit(target: &str, map: &HashMap<String, Location>) -> Option<XY> {
    match map.get(target) {
        None => {
            // implicitly defined point!
            None
        }
        Some(Location::At(p)) => Some(*p),
        Some(Location::Offset(offset, p)) => {
            recursive_resolve_explicit(p, map).map(|p| p + *offset)
        }
        Some(Location::Between(a, b)) => {
            let a = recursive_resolve_explicit(a, map);
            let b = recursive_resolve_explicit(b, map);
            match (a, b) {
                (Some(a), Some(b)) => Some((a + b) / 2),
                _ => None,
            }
        }
    }
}

fn solve_implicit(target: &str, input: &HashMap<String, Location>) -> XY {
    info!("implicit: {}", target);
    let mut vars = good_lp::variables!();
    // good_lp::constraint!()
    todo!()
}

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    let map = input
        .get_lines()
        .map(|line| REGEX.captures(line).expect("invalid line"))
        .map(|captures| {
            (
                captures.name("name").expect("no name").as_str().to_string(),
                Location::from(&captures),
            )
        })
        .collect();

    Input(map)
}

impl<'a> From<&Captures<'a>> for Location {
    fn from(value: &Captures) -> Self {
        if let Some(at) = value.name("at") {
            Location::At(point_from_str(at.as_str()).expect("invalid point"))
        } else if let Some(a) = value.name("between1")
            && let Some(b) = value.name("between2")
        {
            Location::Between(a.as_str().into(), b.as_str().into())
        } else if let Some(offset) = value.name("offset") {
            let point = point_from_str(offset.as_str()).expect("invalid point");
            Location::Offset(point, value.name("offset_point").unwrap().as_str().into())
        } else {
            panic!("invalid location")
        }
    }
}

fn point_from_str(value: &str) -> Option<XY> {
    value.split_once(',').and_then(|(x, y)| {
        Some(XY {
            x: x.parse().ok()?,
            y: y.parse().ok()?,
        })
    })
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
