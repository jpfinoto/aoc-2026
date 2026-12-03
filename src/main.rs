pub mod solutions;
pub mod utils;

use aoc_toolkit::cli::{Config, run};

/// Marker type for solutions.
pub struct Aoc;

fn main() -> Result<(), String> {
    run(
        solutions::get_solvers(),
        Config {
            year: 2026,
            app_name: env!("CARGO_PKG_NAME"),
            solutions_dir: concat!(env!("CARGO_MANIFEST_DIR"), "/src/solutions"),
        },
    )
}
