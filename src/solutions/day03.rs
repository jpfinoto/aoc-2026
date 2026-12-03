use crate::utils::grid::{DenseGrid, XY};
use aoc_toolkit::prelude::*;
use itertools::Itertools;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Ground,
    Tree,
}

pub struct Input(DenseGrid<Tile>);

impl TryFrom<char> for Tile {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Tile::Ground),
            '#' => Ok(Tile::Tree),
            _ => Err("Invalid tile character"),
        }
    }
}

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    Input(DenseGrid::from_dense_chars(input.get_raw()).unwrap())
}

#[solution(day = 3, part = 1)]
fn solve_part_1(Input(grid): Input) -> usize {
    (0..grid.width())
        .cartesian_product(0..grid.height())
        .flat_map(|(x, y)| find_squares(&grid, XY::new(x, y)))
        .count()
}

#[solution(day = 3, part = 2)]
fn solve_part_2(Input(grid): Input) -> usize {
    let unique_squares = (0..grid.width())
        .cartesian_product(0..grid.height())
        .flat_map(|(x, y)| find_squares_rotated(&grid, XY::new(x, y)))
        .collect::<HashSet<_>>();

    #[cfg(test)]
    unique_squares
        .iter()
        .for_each(|points| println!("{points:?}"));

    unique_squares.len()
}

/// Returns a list of (top_left, bottom_right) of found squares.
fn find_squares(grid: &DenseGrid<Tile>, top_left: XY) -> Vec<(XY, XY)> {
    if grid.at(top_left) != Some(&Tile::Tree) {
        return vec![];
    }

    (1..(grid.width() - top_left.x))
        .filter_map(|width| {
            let top_right = top_left + XY::new(width, 0);
            let bottom_left = top_left + XY::new(0, width);
            let bottom_right = top_left + XY::new(width, width);

            (grid.at(top_right) == Some(&Tile::Tree)
                && grid.at(bottom_left) == Some(&Tile::Tree)
                && grid.at(bottom_right) == Some(&Tile::Tree))
            .then_some((top_left, bottom_right))
        })
        .collect()
}

fn find_squares_rotated(grid: &DenseGrid<Tile>, p1: XY) -> Vec<[XY; 4]> {
    if grid.at(p1) != Some(&Tile::Tree) {
        return vec![];
    }

    (0..grid.width())
        .cartesian_product(0..grid.height())
        .map(|(dx, dy)| XY::new(dx, dy))
        .filter_map(|ray| {
            if ray == XY::new(0, 0) {
                return None;
            }

            let p2 = p1 + ray;
            let p3 = p2 + ray.rotate_90_cw();
            let p4 = p1 + ray.rotate_90_cw();

            (grid.at(p2) == Some(&Tile::Tree)
                && grid.at(p3) == Some(&Tile::Tree)
                && grid.at(p4) == Some(&Tile::Tree))
            .then(|| {
                let mut points = vec![p1, p2, p3, p4];
                points.sort_by_key(|p| p.as_tuple());
                points.try_into().unwrap()
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "";

    #[test]
    fn test_part_1() {
        aoc_test!(
            3,
            1,
            1,
            "#...#
.....
.....
.....
#...#"
        );

        aoc_test!(
            3,
            1,
            1,
            "#.###
.##.#
##.##
.#.#.
.##.#"
        );

        aoc_test!(
            3,
            1,
            30,
            "#####
#####
#####
#####
#####"
        );
    }

    #[test]
    fn test_part_2() {
        aoc_test!(
            3,
            2,
            6,
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
        );
        aoc_test!(
            3,
            2,
            196,
            "#######
#######
#######
#######
#######
#######
#######"
        );
    }
}
