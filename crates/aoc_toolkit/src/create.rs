use crate::aoc::{Day, get_days_iter};
use std::path::Path;

const DAY_TEMPLATE: &str = include_str!("day_template.rs.txt");

/// Creates `day{day:02}.rs` from the day template in `solutions_dir` and declares it in `mod.rs`.
pub fn create_day(solutions_dir: &Path, day: Day) -> Result<(), String> {
    if !get_days_iter().any(|d| d == day) {
        return Err(format!("day {day} is not a valid day"));
    }

    let module = format!("day{day:02}");
    let day_path = solutions_dir.join(format!("{module}.rs"));
    if day_path.exists() {
        return Err(format!("{} already exists", day_path.display()));
    }

    let mod_path = solutions_dir.join("mod.rs");
    let mod_source = std::fs::read_to_string(&mod_path)
        .map_err(|e| format!("failed to read {}: {e}", mod_path.display()))?;

    std::fs::write(&day_path, DAY_TEMPLATE.replace("{{day}}", &day.to_string()))
        .map_err(|e| format!("failed to write {}: {e}", day_path.display()))?;
    std::fs::write(&mod_path, add_module(&mod_source, &module))
        .map_err(|e| format!("failed to write {}: {e}", mod_path.display()))?;

    println!("Created {}", day_path.display());
    Ok(())
}

/// Inserts `mod {module};` among the existing `mod dayNN;` lines, keeping them sorted.
fn add_module(mod_source: &str, module: &str) -> String {
    let declaration = format!("mod {module};");
    let mut lines: Vec<&str> = mod_source.lines().collect();
    if lines.iter().any(|line| line.trim() == declaration) {
        return mod_source.to_string();
    }

    let is_day_mod = |line: &&str| line.starts_with("mod day") || line.starts_with("pub mod day");
    let insert_at = lines
        .iter()
        .position(|line| is_day_mod(line) && line.trim_start_matches("pub ") > declaration.as_str())
        .or_else(|| lines.iter().rposition(is_day_mod).map(|i| i + 1))
        .unwrap_or(0);
    lines.insert(insert_at, &declaration);

    let mut result = lines.join("\n");
    result.push('\n');
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOD_RS: &str = "mod day01;\nmod day02;\n\ninclude!(\"x\");\n";

    #[test]
    fn appends_after_last_day() {
        assert_eq!(
            add_module(MOD_RS, "day03"),
            "mod day01;\nmod day02;\nmod day03;\n\ninclude!(\"x\");\n"
        );
    }

    #[test]
    fn inserts_in_order() {
        assert_eq!(
            add_module("mod day01;\nmod day03;\n", "day02"),
            "mod day01;\nmod day02;\nmod day03;\n"
        );
    }

    #[test]
    fn handles_empty_mod_file() {
        assert_eq!(add_module("include!(\"x\");\n", "day01"), "mod day01;\ninclude!(\"x\");\n");
    }

    #[test]
    fn template_has_day_filled_in() {
        let source = DAY_TEMPLATE.replace("{{day}}", "7");
        assert!(source.contains("#[solution(day = 7, part = 1)]"));
        assert!(source.contains("aoc_test!(7, 2,"));
        assert!(!source.contains("{{day}}"));
    }
}
