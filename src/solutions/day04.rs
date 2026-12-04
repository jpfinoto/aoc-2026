use aoc_toolkit::prelude::*;
use itertools::Itertools;
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Letter {
    Known(char),
    Any,
}

#[derive(Debug, Clone)]
struct Barcode {
    colors: Vec<Letter>,
}

pub struct Input {
    instructions: Vec<Barcode>,
}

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
    input
        .instructions
        .into_iter()
        .map(|barcode| {
            let max_len = barcode.colors.len();
            (1..=max_len)
                .flat_map(|len| find_pattern(len, &barcode.colors))
                .next()
                .expect("no match found for barcode")
                .len()
        })
        .sum()
}

#[solution(day = 4, part = 2)]
fn solve_part_2(input: Input) -> usize {
    let long_barcode = input
        .instructions
        .into_iter()
        .flat_map(|barcode| barcode.colors)
        .collect_vec();
    let max_len = long_barcode.len();

    for len in 1..max_len {
        if find_pattern(len, &long_barcode).is_some() {
            return len;
        }
    }

    panic!("no match found for barcode")
}

fn find_pattern(len: usize, constraints: &[Letter]) -> Option<Vec<Letter>> {
    #[cfg(debug_assertions)]
    println!("find pattern of len {len} with constraints {constraints:?}");

    let mut pattern = vec![Letter::Any; len];

    for chunk in &constraints.iter().chunks(len) {
        #[cfg(debug_assertions)]
        println!("pattern: {pattern:?}");

        for (candidate, bound) in pattern.iter_mut().zip(chunk) {
            match (&candidate, bound) {
                // we don't care if the bound is any
                (_, Letter::Any) => {}
                // an unbound pattern gets bound
                (Letter::Any, new_bound) => *candidate = *new_bound,
                // if we're already bound, and we can't match the expected letter, fail
                (Letter::Known(a), Letter::Known(b)) if a != b => {
                    return None;
                }
                _ => {}
            }
        }
    }

    #[cfg(debug_assertions)]
    println!("found: {pattern:?}");

    Some(pattern)
}

impl From<char> for Letter {
    fn from(value: char) -> Self {
        match value {
            '?' => Letter::Any,
            c => Letter::Known(c),
        }
    }
}

impl std::fmt::Display for Letter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Letter::Known(c) => write!(f, "{}", c),
            Letter::Any => write!(f, "?"),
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

    #[test]
    fn test_part_1() {
        aoc_test!(4, 1, 2, "?rv");
        aoc_test!(4, 1, 5, "o??v???y");
    }

    #[test]
    fn test_part_2() {
        aoc_test!(
            4,
            2,
            16,
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
        );
    }
}
