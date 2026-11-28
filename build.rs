use std::env;
use std::fs;
use std::path::Path;

fn main() {
    // Resolve the project root, regardless of the current working directory.
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");

    let solutions_dir = Path::new(&manifest_dir).join("src").join("solutions");

    if !solutions_dir.is_dir() {
        panic!(
            "Solutions directory does not exist: {}",
            solutions_dir.display()
        );
    }

    let mut module_declarations = String::new();
    let mut exists_arms = String::new();
    let mut part1_arms = String::new();
    let mut part2_arms = String::new();

    // Discover year directories.
    let mut years: Vec<_> = fs::read_dir(&solutions_dir)
        .expect("Failed to read solutions directory")
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .collect();

    years.sort_by_key(|entry| entry.file_name());

    for year_entry in years {
        let year_name = year_entry.file_name().to_string_lossy().to_string();

        let year: u32 = match year_name.parse() {
            Ok(year) => year,
            Err(_) => continue,
        };

        let year_path = year_entry.path();

        // Discover puzzle files within the year directory.
        let mut puzzle_files: Vec<_> = fs::read_dir(&year_path)
            .expect("Failed to read year directory")
            .filter_map(Result::ok)
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
            .collect();

        puzzle_files.sort_by_key(|entry| entry.file_name());

        for puzzle_entry in puzzle_files {
            let file_name = puzzle_entry.file_name().to_string_lossy().to_string();

            let day: u32 = match file_name
                .strip_suffix(".rs")
                .and_then(|name| name.parse().ok())
            {
                Some(day) => day,
                None => continue,
            };

            let module_name = format!("year{year}_{day:02}");

            // Register the puzzle module.
            module_declarations.push_str(&format!(
                "#[path = \"{}/{year}/{day:02}.rs\"]\nmod {module_name};\n",
                solutions_dir.display()
            ));

            // Register puzzle existence.
            exists_arms.push_str(&format!("({}, {}) => true,\n", year, day));

            // Register Part 1.
            part1_arms.push_str(&format!(
                "({}, {}) => {}::solve_part1(input),\n",
                year, day, module_name
            ));

            // Register Part 2.
            part2_arms.push_str(&format!(
                "({}, {}) => {}::solve_part2(input),\n",
                year, day, module_name
            ));

            // Re-run the build script when a puzzle file changes.
            println!("cargo:rerun-if-changed={}", puzzle_entry.path().display());
        }
    }

    // Re-run when the solutions directory changes.
    println!("cargo:rerun-if-changed={}", solutions_dir.display());

    let generated = format!(
        r#"
{module_declarations}

pub fn exists(year: u32, day: u32) -> bool {{
    match (year, day) {{
        {exists_arms}
        _ => false,
    }}
}}

pub fn run_part1(year: u32, day: u32, input: &str) -> String {{
    match (year, day) {{
        {part1_arms}
        _ => "Not implemented".to_string(),
    }}
}}

pub fn run_part2(year: u32, day: u32, input: &str) -> String {{
    match (year, day) {{
        {part2_arms}
        _ => "Not implemented".to_string(),
    }}
}}
"#
    );

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let output_path = Path::new(&out_dir).join("solutions.rs");

    fs::write(output_path, generated).expect("Failed to write generated solutions.rs");
}
