use aoc_toolkit::prelude::*;
use itertools::Itertools;
use lazy_static::lazy_static;
use regex::{Match, Regex};
use std::collections::HashSet;
use std::iter;

#[derive(Debug)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace { from: char, to: char },
    Octal,
    Backspace,
}

lazy_static! {
    static ref PARSE_BUTTONS: Regex = Regex::new(concat!(
        r"\[(?:",
        r"(?<backspace>bksp)",
        r"|(?<oct>oct)",
        r"|((?<repfrom>\d)->(?<repto>\d))",
        r"|(/(?<divby>\d))",
        r"|(\*(?<mulby>\d))",
        r"|((?<appendby>\d))",
        r")]"
    ))
    .unwrap();
}

const MAX_DISPLAY_VALUE: i32 = 9999;

pub struct Input(Vec<Button>);

#[solution(day = 5, part = 1)]
fn solve_part_1(Input(buttons): Input) -> i64 {
    let all_nums: HashSet<_> = iter::once(0)
        .chain((1..=3).flat_map(|pushes| {
            iter::repeat_n(buttons.iter(), pushes)
                .multi_cartesian_product()
                .map(|buttons| buttons.iter().fold(0, |value, button| button.apply(value)) as i64)
        }))
        .collect();

    all_nums.iter().sum()
}

#[solution(day = 5, part = 2)]
fn solve_part_2(Input(buttons): Input) -> i64 {
    let mut seen = HashSet::new();
    seen.insert(0);

    loop {
        let mut got_new = false;
        for button in &buttons {
            let new_values: Vec<_> = next_button(&seen, button).collect();

            if !new_values.is_empty() {
                #[cfg(debug_assertions)]
                println!("Pushing {button:?} gives {new_values:?}");
                got_new = true;
            }

            seen.extend(new_values);
        }

        if !got_new {
            break;
        }
    }

    seen.into_iter().map(|n| n as i64).sum()
}

fn next_button(seen: &HashSet<i32>, button: &Button) -> impl Iterator<Item = i32> {
    seen.iter()
        .map(|&value| button.apply(value))
        .filter(|&value| value <= MAX_DISPLAY_VALUE && !seen.contains(&value))
}

impl Button {
    fn apply(&self, value: i32) -> i32 {
        match self {
            Button::Append(num) => value * 10 + num,
            Button::Multiply(num) => value * num,
            Button::Divide(num) => value / num,
            Button::Replace { from, to } => value
                .to_string()
                .replace(*from, &to.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{:o}", value).parse().unwrap(),
            Button::Backspace => value / 10,
        }
    }
}

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    let buttons = PARSE_BUTTONS
        .captures_iter(input.get_raw())
        .map(|cap| {
            if cap.name("backspace").is_some() {
                Button::Backspace
            } else if cap.name("oct").is_some() {
                Button::Octal
            } else if let Some(from) = cap.name("repfrom")
                && let Some(to) = cap.name("repto")
            {
                Button::Replace {
                    from: from.as_str().chars().next().unwrap(),
                    to: to.as_str().chars().next().unwrap(),
                }
            } else if let Some(num) = cap.name("divby") {
                Button::Divide(match_to_num(&num))
            } else if let Some(num) = cap.name("mulby") {
                Button::Multiply(match_to_num(&num))
            } else if let Some(num) = cap.name("appendby") {
                Button::Append(match_to_num(&num))
            } else {
                panic!("Invalid button: {:?}", cap);
            }
        })
        .collect();

    Input(buttons)
}

fn match_to_num(m: &Match) -> i32 {
    m.as_str().parse().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part_1() {
        aoc_test!(5, 1, 4268, TEST_INPUT);
    }

    #[test]
    fn test_part_2() {
        aoc_test!(5, 2, 35332647, TEST_INPUT);
    }
}
