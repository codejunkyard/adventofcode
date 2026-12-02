use std::fs;
use std::path::Path;

pub fn create(year_day: &str) -> Result<(), String> {
    if year_day.len() != 6 || !year_day.chars().all(|c| c.is_ascii_digit()) {
        return Err("Expected format: YYYYDD (e.g. 202601)".into());
    }

    let year: u32 = year_day[..4].parse().map_err(|_| "Invalid year")?;

    let day: u32 = year_day[4..].parse().map_err(|_| "Invalid day")?;

    if !(2015..=9999).contains(&year) {
        return Err("Invalid year".into());
    }

    if !(1..=25).contains(&day) {
        return Err("Day must be between 01 and 25".into());
    }

    let year_dir = format!("src/solutions/{year}");
    let file_path = format!("{year_dir}/{day:02}.rs");

    fs::create_dir_all(&year_dir).map_err(|e| format!("Could not create directory: {e}"))?;

    if Path::new(&file_path).exists() {
        return Err(format!("Solution already exists: {file_path}"));
    }

    let template = format!(
        r##"// Advent of Code {year} - Day {day:02}

pub fn solve_part1(_input: &str) -> String {{
    "Not implemented".to_string()
}}

pub fn solve_part2(_input: &str) -> String {{
    "Not implemented".to_string()
}}

#[cfg(test)]
mod tests {{
    use super::*;

    const SAMPLE_INPUT: &str = r#"Not implemented"#;

    #[test]
    fn part1_example() {{
        assert_eq!(solve_part1(SAMPLE_INPUT), "Not implemented");
    }}

    #[test]
    fn part2_example() {{
        assert_eq!(solve_part2(SAMPLE_INPUT), "Not implemented");
    }}
}}
"##
    );

    fs::write(&file_path, template).map_err(|e| format!("Could not create solution: {e}"))?;

    println!("Created {file_path}");

    Ok(())
}
