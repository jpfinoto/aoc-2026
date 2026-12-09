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
    let mut grid = input;
    solve_while_possible(&mut grid);

    #[cfg(debug_assertions)]
    println!("{grid}");

    grid_score(&grid)
}

#[solution(day = 9, part = 2, unsolved)]
fn solve_part_2(input: Input) -> i64 {
    0
}

fn try_solve(pos: XY, input: &DenseGrid<BoardTile>) -> Option<BoardTile> {
    let Some(BoardTile::MissingTrace) = input.at(pos) else {
        return None;
    };

    let left = input.at(pos.west());
    let right = input.at(pos.east());
    let top = input.at(pos.north());
    let bottom = input.at(pos.south());

    let options = TILE_OPTIONS
        .iter()
        .filter(|tile| tile.is_satisfied_by(&left, &right, &top, &bottom))
        .cloned()
        .collect::<Vec<_>>();

    if let Some([tile]) = options.as_array() {
        return Some(*tile);
    }

    None
}

fn solve_while_possible(grid: &mut DenseGrid<BoardTile>) {
    loop {
        let changes = grid
            .items()
            .filter_map(|(pos, _)| try_solve(pos, grid).map(|tile| (pos, tile)))
            .collect::<Vec<_>>();

        if changes.is_empty() {
            break;
        }

        for (pos, tile) in changes {
            grid.set_at(pos, tile);
        }
    }
}

fn grid_score(grid: &DenseGrid<BoardTile>) -> i64 {
    grid.items()
        .map(|(pos, tile)| tile.score() * (1 + pos.y + pos.x * 1000))
        .sum::<i64>()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

impl ConnectionType {
    fn is_valid_neighbour(&self, other: &Option<ConnectionType>) -> bool {
        #[expect(clippy::match_like_matches_macro, reason = "this is more readable")]
        match (self, other) {
            (Self::Allowed | Self::Required, Some(Self::Allowed | Self::Required)) => true,
            (Self::Forbidden, Some(Self::Forbidden | Self::Allowed) | None) => true,
            _ => false,
        }
    }
}

static TILE_OPTIONS: &[BoardTile] = &[
    BoardTile::Horizontal,
    BoardTile::Vertical,
    BoardTile::CornerTopLeft,
    BoardTile::CornerTopRight,
    BoardTile::CornerBottomLeft,
    BoardTile::CornerBottomRight,
];

impl BoardTile {
    fn score(&self) -> i64 {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::CornerTopLeft => 5,
            Self::CornerTopRight => 7,
            Self::CornerBottomLeft => 11,
            Self::CornerBottomRight => 13,
            _ => 0,
        }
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
                left: ConnectionType::Forbidden,
                right: ConnectionType::Required,
                top: ConnectionType::Required,
                bottom: ConnectionType::Forbidden,
            },
            Self::CornerBottomRight => Connections {
                left: ConnectionType::Required,
                right: ConnectionType::Forbidden,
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
        left: &Option<&BoardTile>,
        right: &Option<&BoardTile>,
        top: &Option<&BoardTile>,
        bottom: &Option<&BoardTile>,
    ) -> bool {
        let my_connections = self.connections();
        my_connections
            .left
            .is_valid_neighbour(&left.map(|t| t.connections().right))
            && my_connections
                .right
                .is_valid_neighbour(&right.map(|t| t.connections().left))
            && my_connections
                .top
                .is_valid_neighbour(&top.map(|t| t.connections().bottom))
            && my_connections
                .bottom
                .is_valid_neighbour(&bottom.map(|t| t.connections().top))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_SHORT: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..\n";
    const EXPECTED_SHORT: &str = "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ";

    const TEST_INPUT_LONG: &str = concat!(
        "..........\n",
        ".|.F..|...\n",
        "..|....-..\n",
        "...L.F-..J\n",
        "L...#...-.\n",
        ".....-...|\n",
        "..7#L..|..\n",
        "|.........\n",
        "..||..-.-.\n",
        "..........",
    );

    const EXPECTED_LONG: &str = concat!(
        "F7F-.....7\n",
        "|||F..|L..\n",
        "..||FJL-..\n",
        "...LJF-..J\n",
        "L..7#L..-7\n",
        "F..JF-.F7|\n",
        "|F7#L..|||\n",
        "|||F...JLJ\n",
        "||||..---7\n",
        "LJLJL----J",
    );

    fn parse(text: &str) -> DenseGrid<BoardTile> {
        DenseGrid::from_dense_chars(text).expect("it should parse")
    }

    #[test]
    fn test_part_1() {
        aoc_test!(9, 1, 1853455, TEST_INPUT_LONG);
    }

    #[test]
    fn test_part_2() {
        aoc_test!(9, 2, 6, TEST_INPUT_SHORT);
    }

    #[test]
    fn test_solve() {
        let mut grid = parse(TEST_INPUT_SHORT);
        solve_while_possible(&mut grid);
        println!("{grid}");
        assert_eq!(EXPECTED_SHORT, format!("{grid}").trim());
    }

    #[test]
    fn test_solve_long() {
        let mut grid = parse(TEST_INPUT_LONG);
        solve_while_possible(&mut grid);
        println!("{grid}");
        assert_eq!(EXPECTED_LONG, format!("{grid}").trim());
    }

    #[test]
    fn test_horizontal() {
        let mut grid = parse("F..\nL.J");
        solve_while_possible(&mut grid);
        assert_eq!("F-7\nL-J", format!("{grid}").trim());
    }

    #[test]
    fn test_score() {
        assert_eq!(grid_score(&parse("F-7\n|#|\nL-J")), 50104)
    }
}
