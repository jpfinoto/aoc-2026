use aoc_toolkit::prelude::*;
use crate::utils::tile_enum::tile_enum;

tile_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum BoardTile {
        MissingTrace => '.',
        Obstacle => '#',
        Vertical => '|',
        Horizontal => '-',
        CornerBelowRight => 'F',
        CornerBelowLeft => '7',
        CornerAboveRight => 'L',
        CornerAboveLeft => 'J',
    }
}

pub struct Input;

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    Input {}
}

#[solution(day = 9, part = 1)]
fn solve_part_1(input: Input) -> i64 {
    0
}

#[solution(day = 9, part = 2)]
fn solve_part_2(input: Input) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "";

    #[test]
    fn test_part_1() {
        aoc_test!(9, 1, 3, TEST_INPUT);
    }

    #[test]
    fn test_part_2() {
        aoc_test!(9, 2, 6, TEST_INPUT);
    }
}
