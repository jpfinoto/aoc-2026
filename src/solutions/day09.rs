use crate::utils::grid::{DenseGrid, XY};
use crate::utils::tile_enum::tile_enum;
use aoc_toolkit::prelude::*;
use std::collections::HashSet;
use std::hash::Hash;

tile_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

#[solution(day = 9, part = 1, unsolved)]
fn solve_part_1(Input(input): Input) -> i64 {
    let mut grid = input;
    solve_while_possible(&mut grid);

    #[cfg(debug_assertions)]
    println!("{grid}");

    grid_score(&grid)
}

#[solution(day = 9, part = 2)]
fn solve_part_2(Input(input): Input) -> i64 {
    let result = solve_fully(input);

    grid_score(&result.expect("Failed to solve fully"))
}

#[derive(Debug, Hash, Eq, PartialEq, Clone)]
struct State {
    grid: DenseGrid<BoardTile>,
    total_wire_tiles: usize,
}

fn solve_fully(mut grid: DenseGrid<BoardTile>) -> Option<DenseGrid<BoardTile>> {
    // solve as much as we can
    assert!(solve_while_possible(&mut grid));

    let result = pathfinding::directed::dfs::dfs(
        State {
            total_wire_tiles: grid
                .items()
                .filter(|(_, tile)| !matches!(tile, BoardTile::Obstacle))
                .count(),
            grid,
        },
        |state| {
            // we assume the grid is as solved as it can be
            let Some(candidate) = find_first_unsolved(&state.grid) else {
                // we don't have any unsolved candidates, which means that the grid is fully
                // solved but the success function failed, so there are no valid successors
                // from this state.
                debug_assert!(!is_fully_connected(state));
                return vec![];
            };

            options_at(candidate, &state.grid)
                .into_iter()
                .filter_map(|tile| {
                    // set the candidate and try to solve as much as we can
                    let mut new_grid = state.grid.clone();
                    new_grid.set_at(candidate, tile);

                    // if it finds an impossible condition then this is not a valid successor
                    if !solve_while_possible(&mut new_grid) {
                        println!("Impossible");
                        return None;
                    }

                    let new_state = State {
                        grid: new_grid,
                        total_wire_tiles: state.total_wire_tiles,
                    };

                    // make sure we don't have islands
                    if let Some(island) = find_island(&new_state)
                        && island.len() != new_state.total_wire_tiles
                    {
                        println!("Culled because of island");
                        None
                    } else {
                        Some(new_state)
                    }
                })
                .collect::<Vec<_>>()
        },
        |state| find_first_unsolved(&state.grid).is_none() && is_fully_connected(&state),
    );

    result.and_then(|states| states.into_iter().last().map(|state| state.grid))
}

fn is_fully_connected(state: &State) -> bool {
    // we assume the grid is fully solved
    debug_assert!(find_first_unsolved(&state.grid).is_none());

    let (visited, _open_connections) = flood_fill(
        state
            .grid
            .items()
            .find_map(|(pos, tile)| matches!(tile, BoardTile::CornerTopLeft).then_some(pos))
            .expect("there should be at least one thing in the grid"),
        &state.grid,
    );

    visited.len() == state.total_wire_tiles
}

/// checks if there is a fully connected island somewhere (this could be the whole grid)
fn find_island(state: &State) -> Option<HashSet<XY>> {
    state
        .grid
        .items()
        .filter_map(|(pos, tile)| matches!(tile, BoardTile::CornerTopLeft).then_some(pos))
        .find_map(|pos| {
            let (visited, open_connections) = flood_fill(pos, &state.grid);
            if !open_connections {
                // a fully connected island has no connections
                Some(visited)
            } else {
                None
            }
        })
}

fn flood_fill(start: XY, grid: &DenseGrid<BoardTile>) -> (HashSet<XY>, bool) {
    let mut visited = HashSet::<XY>::new();
    let mut pending = vec![start];
    let mut open_connections = false;

    while let Some(next) = pending.pop() {
        if visited.contains(&next) {
            continue;
        }

        let Some(tile) = grid.at(next) else {
            panic!("there should be a tile at {next}");
        };

        if matches!(tile, BoardTile::Obstacle) {
            panic!("tile connects to an obstacle");
        }

        if matches!(tile, BoardTile::MissingTrace) {
            // we could still connect to something
            // so we mark the open connection but don't count it
            open_connections = true;
            continue;
        }

        // tils is valid so we count it
        visited.insert(next);

        let connections = tile.connections();

        // at this point everything is required,
        // so we just flood fill the ones that should be connected

        if connections.left == ConnectionType::Required {
            pending.push(next.west());
        }

        if connections.right == ConnectionType::Required {
            pending.push(next.east());
        }

        if connections.top == ConnectionType::Required {
            pending.push(next.north());
        }

        if connections.bottom == ConnectionType::Required {
            pending.push(next.south());
        }
    }

    (visited, open_connections)
}

enum SolutionStatus {
    Solved(BoardTile),
    Impossible,
    Unresolved,
    AlreadySolved,
}

fn try_solve(pos: XY, input: &DenseGrid<BoardTile>) -> SolutionStatus {
    let Some(BoardTile::MissingTrace) = input.at(pos) else {
        return SolutionStatus::AlreadySolved;
    };

    let options = options_at(pos, input);

    if options.is_empty() {
        SolutionStatus::Impossible
    } else if let Some([tile]) = options.as_array() {
        SolutionStatus::Solved(*tile)
    } else {
        SolutionStatus::Unresolved
    }
}

fn find_first_unsolved(input: &DenseGrid<BoardTile>) -> Option<XY> {
    input
        .items()
        .find_map(|(pos, tile)| matches!(tile, BoardTile::MissingTrace).then_some(pos))
}

fn options_at(pos: XY, input: &DenseGrid<BoardTile>) -> Vec<BoardTile> {
    let left = input.at(pos.west());
    let right = input.at(pos.east());
    let top = input.at(pos.north());
    let bottom = input.at(pos.south());

    TILE_OPTIONS
        .iter()
        .filter(|tile| tile.is_satisfied_by(&left, &right, &top, &bottom))
        .cloned()
        .collect::<Vec<_>>()
}

/// returns true if it's possible to continue with some assumptions,
/// or false if the grid is impossible
fn solve_while_possible(grid: &mut DenseGrid<BoardTile>) -> bool {
    let mut pending: HashSet<XY> = HashSet::from_iter(
        grid.items()
            .filter_map(|(pos, tile)| matches!(tile, BoardTile::MissingTrace).then_some(pos)),
    );

    loop {
        let mut changed = false;
        for pos in pending.clone().into_iter() {
            match try_solve(pos, grid) {
                SolutionStatus::Solved(tile) => {
                    grid.set_at(pos, tile);
                    pending.remove(&pos);
                    changed = true;
                }
                SolutionStatus::Impossible => {
                    return false;
                }
                _ => {}
            }
        }

        if !changed {
            break;
        }
    }

    true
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
    const FULLY_SOLVED_SHORT: &str = "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ";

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

    const FULLY_SOLVED_LONG: &str = concat!(
        "F7F-7F7F-7\n",
        "|||FJ||L7|\n",
        "||||FJL-J|\n",
        "|LJLJF---J\n",
        "L--7#L---7\n",
        "F--JF-7F7|\n",
        "|F7#L7||||\n",
        "|||F7|LJLJ\n",
        "|||||L---7\n",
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
        aoc_test!(9, 2, 662985, TEST_INPUT_SHORT);
        aoc_test!(9, 2, 2663193, TEST_INPUT_LONG);
    }

    #[test]
    fn test_solve() {
        let mut grid = parse(TEST_INPUT_SHORT);
        assert!(solve_while_possible(&mut grid));
        println!("{grid}");
        assert_eq!(EXPECTED_SHORT, format!("{grid}").trim());
    }

    #[test]
    fn test_solve_long() {
        let mut grid = parse(TEST_INPUT_LONG);
        assert!(solve_while_possible(&mut grid));
        println!("{grid}");
        assert_eq!(EXPECTED_LONG, format!("{grid}").trim());
    }

    #[test]
    fn test_solve_fully() {
        let grid = parse(TEST_INPUT_SHORT);
        let solved_grid = solve_fully(grid).expect("failed to solve");
        println!("{solved_grid}");
        assert_eq!(FULLY_SOLVED_SHORT, format!("{solved_grid}").trim());
    }

    #[test]
    fn test_solve_fully_long() {
        let grid = parse(TEST_INPUT_LONG);
        let solved_grid = solve_fully(grid).expect("failed to solve");
        println!("{solved_grid}");
        assert_eq!(FULLY_SOLVED_LONG, format!("{solved_grid}").trim());
    }

    #[test]
    fn test_horizontal() {
        let mut grid = parse("F..\nL.J");
        assert!(solve_while_possible(&mut grid));
        assert_eq!("F-7\nL-J", format!("{grid}").trim());
    }

    #[test]
    fn test_score() {
        assert_eq!(grid_score(&parse("F-7\n|#|\nL-J")), 50104)
    }
}
