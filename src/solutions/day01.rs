use aoc_toolkit::prelude::*;
use itertools::Itertools;

pub struct Input(Vec<i64>);

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    Input(
        input
            .get_lines()
            .map(|line| line.parse().unwrap())
            .collect(),
    )
}

#[solution(day = 1, part = 1)]
fn solve_part_1(input: Input) -> i64 {
    solve_by_key(input, |(_, count)| usize::MAX - *count)
}

#[solution(day = 1, part = 2)]
fn solve_part_2(input: Input) -> i64 {
    solve_by_key(input, |(_, count)| *count)
}

fn solve_by_key(input: Input, key: impl Fn(&(i64, usize)) -> usize) -> i64 {
    input
        .0
        .into_iter()
        .counts()
        .into_iter()
        .sorted_by_key(key)
        .take(3)
        .map(|(value, _)| value)
        .reduce(|acc, value| acc * value)
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part_1() {
        aoc_test!(1, 1, 186276, TEST_INPUT);
    }

    #[test]
    fn test_part_2() {
        aoc_test!(1, 2, 193050, TEST_INPUT);
    }
}
