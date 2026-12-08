# Advent of Code 2026

An overcomplicated setup for getting inputs and benchmarking the solutions!

# Results

<!---BENCH_START--->

Benchmark CPU: **4x Neoverse-N2**

`|##############----------| 14/24 stars`

| Day                          | Part 1            | Part 2             |
|------------------------------|-------------------|--------------------|
| [01](src/solutions/day01.rs) | 74.9µs / 41 KiB   | 73.8µs / 41 KiB    |
| [02](src/solutions/day02.rs) | 4.9µs / 1 KiB     | 6.5µs / 1 KiB      |
| [03](src/solutions/day03.rs) | 429.0µs / 48 KiB  | 99.9ms / 227 KiB   |
| [04](src/solutions/day04.rs) | 993.5µs / 194 KiB | 9.1ms / 277 KiB    |
| [05](src/solutions/day05.rs) | 94.1µs / 1 KiB    | 10.1ms / 160 KiB   |
| [06](src/solutions/day06.rs) | 365.5ms / 458 KiB | -                  |
| [07](src/solutions/day07.rs) | 618.9µs / 113 KiB | -                  |
| [08](src/solutions/day08.rs) | 1.7µs / 32 bytes  | 364.8ms / 32 bytes |
| 09                           | -                 | -                  |
| 10                           | -                 | -                  |
| 11                           | -                 | -                  |
| 12                           | -                 | -                  |

<!---BENCH_END--->

# Setup

You need to create a file called `token.txt` in the root of this repo with your API key to be able to download
puzzle inputs. You can get this from the `session` cookie while logged in on the website. `token.txt` is gitignored.

Inputs are downloaded once and cached in your OS cache directory, keyed by a hash of the token (e.g.
`~/.cache/aoc-2026/<token-hash>/inputs/2026/<day>.txt` on Linux).

# Solving

- Run `cargo run create` to create the next day from the [day template](#day-template), or `cargo run create <day>`
  for a specific day. This writes `src/solutions/day{n:02}.rs` with the day number filled in and declares the module
  in `src/solutions/mod.rs`.
- To create a day by hand, use the format `day{n:02}.rs` (e.g. `day01.rs`) in the `src/solutions` folder and declare
  the module in `src/solutions/mod.rs`.
- Use the `#[parser]` and `#[solution(day = DAY, part = PART)]` macros to define the input parser and the solution
  function
- Each day file must define **both** parts, or the build fails. For a part you haven't solved yet, use
  `#[solution(day = DAY, part = PART, unsolved)]`; it returns no answer and shows up as `-`
- Use `cargo run` to solve the latest solved day
- Alternatively, use `cargo run solve <day>` to solve a specific day.
- Shared helpers for solutions (like `src/utils/grid.rs`) live in `src/utils`

# Benchmarks

To update the benchmark, run `cargo run --release bench`.

To re-run a single day, run `cargo run --release bench <day>`. The results for the other days are taken from
`.benchmark_cache.toml`. If the cache is missing or was made on a different CPU, all days are benchmarked again.

Both commands rewrite the results table in this README between the `BENCH_START`/`BENCH_END` markers.

The benchmark runs the solution function for each part of each day, one after the other, and measures the average
execution time and the peak heap usage.

Heap usage is measured on the second call to each solver, so if you have some kind of `lazy_static` that gets allocated
on the first run it will NOT be measured! Stack usage is also not measured.

## GitHub Actions

The benchmark can run automatically via GitHub Actions on every push to main. To enable this:

1. Add your Advent of Code session token as a repository secret named `AOC_TOKEN` (Settings > Secrets and variables >
   Actions > New repository secret)
2. The workflow will automatically run benchmarks and commit the updated README.md

# Day Template

`cargo run create` uses the template in `crates/aoc_toolkit/src/day_template.rs.txt`, with `{{day}}` replaced by the
day number. For day 1 it looks like this:

```rust
use aoc_toolkit::prelude::*;

pub struct Input;

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    Input {}
}

#[solution(day = 1, part = 1)]
fn solve_part_1(input: Input) -> i64 {
    0
}

#[solution(day = 1, part = 2)]
fn solve_part_2(input: Input) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "";

    #[test]
    fn test_part_1() {
        aoc_test!(1, 1, 3, TEST_INPUT);
    }

    #[test]
    fn test_part_2() {
        aoc_test!(1, 2, 6, TEST_INPUT);
    }
}
```

# Inner Workings

## Project layout

| Path                     | Contents                                            |
|--------------------------|-----------------------------------------------------|
| `src/`                   | This year's solutions (`src/solutions`) and helpers |
| `crates/aoc_toolkit`     | Year-independent core                               |
| `crates/derive_solution` | The `#[parser]` and `#[solution]` procedural macros |
| `crates/aoc_build`       | Code generation used by `build.rs`                  |

`src/main.rs` declares the `Aoc` marker type and hands the generated solver map to `aoc_toolkit::cli::run`, together
with the year and the name used for the input cache directory.

## Macros

The `#[parser]` macro generates a `From<&PuzzleInput>` implementation for the input type:

```rust
impl From<&PuzzleInput> for Input {
    fn from(input: &PuzzleInput) -> Self {
        parse_input(input).into()
    }
}
```

The `#[solution]` macro expands to something like this:

```rust
impl aoc_toolkit::Solver<DAY, PART> for crate::Aoc {
    type Input = Input;
    fn solve(&self, input: Self::Input) -> Option<impl Display + Debug> {
        Some(solve_part_1(input))
    }
}
```

`Solver` is implemented on `Aoc`, a type defined in this crate, because Rust doesn't allow implementing a trait from
`aoc_toolkit` for a type that also comes from `aoc_toolkit` (the orphan rule).
