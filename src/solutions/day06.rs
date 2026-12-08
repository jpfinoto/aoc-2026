#![expect(unused)]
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

struct SolutionState<'a> {
    known: HashMap<XY, i64>,
    pending: HashSet<i64>,
    adjacency_list: &'a AdjacencyList,
}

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
#[allow(dead_code)]
fn solve_part_2(Input(connections): Input) -> String {
    let adjacency_list: AdjacencyList = build_adjacency(&connections);

    let known = HashMap::from_iter(
        KNOWN_COORDS
            .iter()
            .enumerate()
            .map(|(i, p)| (*p, (i + 1) as i64)),
    );
    let mut pending: HashSet<i64> = adjacency_list.keys().copied().collect();
    pending = pending
        .difference(&known.values().copied().collect())
        .copied()
        .collect();

    let state = SolutionState {
        known,
        pending,
        adjacency_list: &adjacency_list,
    };

    #[expect(unused)]
    let next_state = state.collapse().unwrap();

    "".to_string()
}

impl<'a> SolutionState<'a> {
    /// returns an iterator of possible next collapses
    fn collapse(&self) -> Option<SolutionState<'a>> {
        let candidates: Vec<_> = self
            .known
            .keys()
            .flat_map(|p| p.cardinal_neighbours())
            .filter(|&p| !self.known.contains_key(&p))
            .map(|p| (p, self.candidates_at(p)))
            // .filter_map(|(p, options)| {
            //     (options.len() == 1).then(|| (p, options.into_iter().next().unwrap()))
            // })
            .sorted_by_key(|(_, options)| options.len())
            .collect();

        println!("{candidates:?}");

        // okay, now we have all candidates and what goes in them.
        // we're trying to be deterministic here, so they should all be exactly collapsible
        if candidates.is_empty() {
            return None;
        }

        let next_pending = self.pending.clone();
        // .difference(&candidates.iter().map(|(_, n)| *n).collect())
        // .cloned()
        // .collect();

        Some(SolutionState {
            known: self
                .known
                .iter()
                .map(|(x, y)| (*x, *y))
                // .chain(candidates)
                .collect(),
            pending: next_pending,
            adjacency_list: self.adjacency_list,
        })
    }

    /// returns the numbers could go into a cell
    fn candidates_at(&self, p: XY) -> HashSet<i64> {
        // get the intersection of the possible neighbours of all neighbours (not pending)
        // if it has no collapsed neighbours this will return all pending numbers
        println!("checking {p}");
        p.cardinal_neighbours()
            .flat_map(|p2| self.known.get(&p2).and_then(|n| self.adjacency_list.get(n)))
            .fold(self.pending.clone(), |a, other| {
                println!("{a:?} {other:?}");
                a.intersection(other).cloned().collect()
            })
    }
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
