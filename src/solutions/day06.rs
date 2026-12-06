use crate::utils::grid::XY;
use aoc_toolkit::prelude::*;
use itertools::Itertools;
use std::collections::{HashMap, HashSet};

type AdjacencyList = HashMap<i64, HashSet<i64>>;
type Connections = HashMap<i64, Vec<i64>>;

pub struct Input(Connections);

#[cfg(test)]
const KNOWN_COORDS: [XY; 3] = [XY::new(11, 20), XY::new(10, 22), XY::new(12, 20)];
#[cfg(test)]
const TARGET: i64 = 7;

#[cfg(not(test))]
const KNOWN_COORDS: [XY; 3] = [XY::new(47, 30), XY::new(29, 59), XY::new(56, 35)];
#[cfg(not(test))]
const TARGET: i64 = 2026;

#[solution(day = 6, part = 1)]
fn solve_part_1(Input(connections): Input) -> i64 {
    let adjacency_list: AdjacencyList = build_adjacency(&connections);
    let corners = find_corners(&adjacency_list);

    connections
        .keys()
        .find(|&&point| {
            // check that the distance to the corners is all the same
            corners
                .map(|corner| distance(point, corner, &adjacency_list))
                .iter()
                .tuple_windows()
                .all(|(a, b)| a == b)
        })
        .cloned()
        .expect("no center found")
}

#[solution(day = 6, part = 2, unsolved)]
fn solve_part_2(Input(connections): Input) -> String {
    let adjacency_list: AdjacencyList = build_adjacency(&connections);
    let max_size = *adjacency_list.keys().max().unwrap() + 100;
    let distances_to_points: Vec<(XY, i64)> = (1..=3)
        .map(|n| {
            (
                KNOWN_COORDS[(n as usize) - 1],
                distance(TARGET, n, &adjacency_list),
            )
        })
        .collect();

    all_points(max_size)
        .filter(|p| satisfies_all(*p, &distances_to_points))
        .map(|p| format!("{},{}", p.x, p.y))
        .inspect(|p| println!("Found {p}"))
        .last()
        .expect("no point found")
}

fn satisfies_all(p: XY, distances: &[(XY, i64)]) -> bool {
    distances
        .iter()
        .all(|(p2, d)| (p - *p2).taxicab_length() == *d)
}

fn all_points(size: i64) -> impl Iterator<Item = XY> {
    (0..size)
        .cartesian_product(0..size)
        .map(|(x, y)| XY { x, y })
}

fn find_corners(adj: &AdjacencyList) -> [i64; 4] {
    adj.iter()
        .filter_map(|(k, neighbours)| neighbours.len().eq(&2).then_some(*k))
        .collect_array()
        .expect("Empty list")
}

fn distance(from: i64, to: i64, adjacency_list: &AdjacencyList) -> i64 {
    pathfinding::directed::dijkstra::dijkstra(
        &from,
        |x| {
            adjacency_list
                .get(x)
                .expect("Invalid adjacency list")
                .iter()
                .map(|&n| (n, 1))
                .collect_vec()
        },
        |&p| p == to,
    )
    .expect("No path found")
    .0
    .len() as i64
        - 1
}

fn build_adjacency(connections: &Connections) -> AdjacencyList {
    let mut adjacency = HashMap::new();

    for (parent, children) in connections {
        adjacency
            .entry(*parent)
            .or_insert_with(HashSet::new)
            .extend(children);

        for child in children {
            adjacency
                .entry(*child)
                .or_insert_with(HashSet::new)
                .insert(*parent);
        }
    }

    adjacency
}

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    Input(
        input
            .get_lines()
            .flat_map(|line| {
                let (left, right) = line.split('-').next_tuple()?;
                Some((
                    left.parse().ok()?,
                    right.split(',').flat_map(str::parse).collect(),
                ))
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part_1() {
        aoc_test!(6, 1, 6, TEST_INPUT);
    }

    #[test]
    fn test_part_2() {
        aoc_test!(6, 2, "12,22", TEST_INPUT);
    }
}
