// Lets macro-generated `::aoc_toolkit::...` paths resolve inside this crate too.
extern crate self as aoc_toolkit;

pub mod aoc;
pub mod bench;
mod benchmark_cache;
pub mod cli;
mod create;
pub mod inputs;
mod readme;
mod utils;

pub use aoc::{Day, Part, PuzzleInput, PuzzleSource, Solver, SolverMap};
pub use derive_solution::{parser, solution};

/// Import shortcut for solution files: `use aoc_toolkit::prelude::*;`
pub mod prelude {
    pub use crate::aoc::{PuzzleInput, Solver};
    pub use crate::aoc_test;
    pub use derive_solution::{parser, solution};
}

/// Marker type for tests in this crate.
#[cfg(test)]
pub struct Aoc;
