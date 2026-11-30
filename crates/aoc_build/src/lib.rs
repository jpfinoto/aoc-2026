use quote::quote;
use regex::Regex;
use std::error::Error;
use std::path::Path;

/// Lists the day numbers of every `dayNN.rs` file in `solutions_path`.
pub fn get_solved_days(solutions_path: &Path) -> Result<Vec<usize>, Box<dyn Error>> {
    let day_regex = Regex::new(r"^day(?<day>\d{2})\.rs$")?;
    std::fs::read_dir(solutions_path)?
        .filter_map(|entry_result| {
            let entry = match entry_result.map_err(|e| format!("Failed to read entry: {}", e)) {
                Ok(entry) => entry,
                Err(e) => {
                    return Some(Err(e));
                }
            };
            let file_name_raw = entry.file_name();
            let file_name = file_name_raw.to_string_lossy();
            // if this file name doesn't match the regex, skip it
            let captures = day_regex.captures(&file_name)?;
            Some(Ok(captures
                .name("day")
                .expect("the regex should always capture the day number")
                .as_str()
                .parse::<usize>()
                .expect(
                    "the regex should always capture a valid day number",
                )))
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(From::from)
}

/// Build-script entry point: scans `src/solutions` and writes `$OUT_DIR/solved_days.rs`,
/// which defines `get_solvers()` for every solved day. Include it with
/// `include!(concat!(env!("OUT_DIR"), "/solved_days.rs"));`.
pub fn generate_solvers() {
    println!("cargo::rerun-if-changed=src/solutions");
    println!("cargo::rerun-if-changed=build.rs");

    let solutions_path = Path::new("src/solutions");
    let solved_days = get_solved_days(solutions_path).unwrap();

    let out_dir = std::env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("solved_days.rs");

    let generated_code = generate_solver_map(solved_days);

    std::fs::write(&dest_path, generated_code).expect("Failed to write solved_days.rs");
}

/// Generates the source of `get_solvers()`, mapping `(day, part)` to the
/// `Solver` impls on the binary crate's `crate::Aoc` marker type.
pub fn generate_solver_map(days: Vec<usize>) -> String {
    let hashmap_code = quote! {
        use std::collections::HashMap;
        use aoc_toolkit::{Solver, SolverMap};
        use crate::Aoc;

        pub fn get_solvers() -> SolverMap {
            let mut map: SolverMap = HashMap::new();
            #(map.insert(
                (#days, 1),
                Box::new(
                    |input| <Aoc as Solver<#days, 1>>::solve(&Aoc, input.into()).map(|solution| solution.to_string())
                )
            );)*
            #(map.insert(
                (#days, 2),
                Box::new(
                    |input| <Aoc as Solver<#days, 2>>::solve(&Aoc, input.into()).map(|solution| solution.to_string())
                )
            );)*
            map
        }
    };

    // Format the generated code with prettyplease.
    prettyplease::unparse(&syn::parse2(hashmap_code).unwrap())
}
