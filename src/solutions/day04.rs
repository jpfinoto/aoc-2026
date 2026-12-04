use aoc_toolkit::prelude::*;
use itertools::Itertools;
use std::iter::repeat_n;
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Letter {
    Known(char),
    Illegible,
}

#[derive(Debug, Clone)]
struct Barcode {
    colors: Vec<Letter>,
}

pub struct Input {
    instructions: Vec<Barcode>,
}

const OPTIONS: &[Letter] = &[
    Letter::Known('r'),
    Letter::Known('o'),
    Letter::Known('y'),
    Letter::Known('g'),
    Letter::Known('b'),
    Letter::Known('v'),
];

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    Input {
        instructions: input
            .get_lines()
            .map(|line| line.parse().unwrap())
            .collect(),
    }
}

#[solution(day = 4, part = 1)]
fn solve_part_1(input: Input) -> usize {
    let mut total = 0;

    'outer: for barcode in input.instructions {
        for len in 1..=barcode.colors.len() {
            for pattern in repeat_n(OPTIONS.iter().cloned(), len).multi_cartesian_product() {
                if generator_matches(&pattern, &barcode) {
                    total += len;
                    continue 'outer;
                }
            }
        }

        panic!("no match found for barcode {barcode:?}");
    }

    total
}

#[solution(day = 4, part = 2, unsolved)]
fn solve_part_2(input: Input) -> i64 {
    0
}

fn generator_matches(generator: &[Letter], barcode: &Barcode) -> bool {
    barcode
        .colors
        .iter()
        .zip(generator.iter().cycle())
        //.inspect(|(a, b)| println!("{a:?} {b:?}"))
        .all(|(a, b)| match (a, b) {
            (Letter::Illegible, _) => true,
            (Letter::Known(c), Letter::Known(d)) => c == d,
            _ => false,
        })
}

impl From<char> for Letter {
    fn from(value: char) -> Self {
        match value {
            '?' => Letter::Illegible,
            c => Letter::Known(c),
        }
    }
}

impl std::fmt::Display for Letter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Letter::Known(c) => write!(f, "{}", c),
            Letter::Illegible => write!(f, "?"),
        }
    }
}

impl FromStr for Barcode {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let colors = s.chars().map(|c| c.into()).collect();

        Ok(Barcode { colors })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "";

    #[test]
    fn test_part_1() {
        aoc_test!(4, 1, 2, "?rv");
        aoc_test!(4, 1, 2, "o??v???y");
    }

    #[test]
    fn test_part_2() {
        aoc_test!(4, 2, 6, TEST_INPUT);
    }
}
