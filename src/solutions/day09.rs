use crate::utils::grid::{DenseGrid, XY};
use crate::utils::tile_enum::tile_enum;
use aoc_toolkit::prelude::*;

tile_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum BoardTile {
        MissingTrace => '.',
        Obstacle => '#',
        Vertical => '|',
        Horizontal => '-',
        CornerTopLeft => 'F',
        CornerTopRight => '7',
        CornerBottomLeft => 'L',
        CornerBottomRight => 'J',
    }
}

pub struct Input(DenseGrid<BoardTile>);

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    Input(DenseGrid::from_dense_chars(input.get_raw()).expect("Failed to parse input"))
}

#[solution(day = 9, part = 1)]
fn solve_part_1(Input(input): Input) -> i64 {
    0
}

#[solution(day = 9, part = 2)]
fn solve_part_2(input: Input) -> i64 {
    0
}

fn try_solve(pos: XY, input: &DenseGrid<BoardTile>) -> Option<BoardTile> {
    let Some(BoardTile::MissingTrace) = input.at(pos) else {
        return None;
    };

    let neighbours = pos.cardinal_neighbours();

    todo!()
}

enum ConnectionType {
    Allowed,
    Required,
    Forbidden,
}

struct Connections {
    left: ConnectionType,
    right: ConnectionType,
    top: ConnectionType,
    bottom: ConnectionType,
}

impl BoardTile {
    fn score(&self) -> i64 {
        0
    }

    fn connections(&self) -> Connections {
        match self {
            Self::Horizontal => Connections {
                left: ConnectionType::Required,
                right: ConnectionType::Required,
                top: ConnectionType::Forbidden,
                bottom: ConnectionType::Forbidden,
            },
            Self::Vertical => Connections {
                left: ConnectionType::Forbidden,
                right: ConnectionType::Forbidden,
                top: ConnectionType::Required,
                bottom: ConnectionType::Required,
            },
            Self::CornerTopLeft => Connections {
                left: ConnectionType::Forbidden,
                right: ConnectionType::Required,
                top: ConnectionType::Forbidden,
                bottom: ConnectionType::Required,
            },
            Self::CornerTopRight => Connections {
                left: ConnectionType::Required,
                right: ConnectionType::Forbidden,
                top: ConnectionType::Forbidden,
                bottom: ConnectionType::Required,
            },
            Self::CornerBottomLeft => Connections {
                left: ConnectionType::Required,
                right: ConnectionType::Forbidden,
                top: ConnectionType::Required,
                bottom: ConnectionType::Forbidden,
            },
            Self::CornerBottomRight => Connections {
                left: ConnectionType::Forbidden,
                right: ConnectionType::Required,
                top: ConnectionType::Required,
                bottom: ConnectionType::Forbidden,
            },
            Self::MissingTrace => Connections {
                left: ConnectionType::Allowed,
                right: ConnectionType::Allowed,
                top: ConnectionType::Allowed,
                bottom: ConnectionType::Allowed,
            },
            Self::Obstacle => Connections {
                left: ConnectionType::Forbidden,
                right: ConnectionType::Forbidden,
                top: ConnectionType::Forbidden,
                bottom: ConnectionType::Forbidden,
            },
        }
    }

    fn is_satisfied_by(
        &self,
        left: Option<BoardTile>,
        right: Option<BoardTile>,
        top: Option<BoardTile>,
        bottom: Option<BoardTile>,
    ) -> bool {
        let my_connections = self.connections();
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "...#..
......
F...F.
L..7..
......
...#..";

    #[test]
    fn test_part_1() {
        aoc_test!(9, 1, 3, TEST_INPUT);
    }

    #[test]
    fn test_part_2() {
        aoc_test!(9, 2, 6, TEST_INPUT);
    }
}
