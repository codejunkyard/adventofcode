use std::{env, fs, path::Path};

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let mut modules = String::new();
    let mut match_arms = String::new();
    let mut exists_patterns = Vec::new();

    for entry in fs::read_dir(".").unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();

        if !path.is_dir() {
            continue;
        }

        let Some(year) = path.file_name().unwrap().to_str() else {
            continue;
        };

        if year.parse::<u32>().is_err() {
            continue;
        }

        for file in fs::read_dir(&path).unwrap() {
            let file = file.unwrap();
            let file_path = file.path();

            if file_path.extension().is_none_or(|ext| ext != "rs") {
                continue;
            }

            let day = file_path.file_stem().unwrap().to_str().unwrap();
            let day_number = day.parse::<u32>().unwrap();
            let absolute_path = fs::canonicalize(&file_path).unwrap();

            let module_name = format!("year{}_{}", year, day);

            modules.push_str(&format!(
                "#[path = \"{}\"] pub mod {};\n",
                absolute_path.display(),
                module_name
            ));

            match_arms.push_str(&format!(
                "({}, {}) => {{ {}::solve(input); true }},\n",
                year, day_number, module_name
            ));

            exists_patterns.push(format!("({}, {})", year, day_number));
        }
    }

    let exists_patterns = exists_patterns.join(" | ");

    let generated = format!(
        "{modules}

        pub fn exists(year: u32, day: u32) -> bool {{
            matches!((year, day), {exists_patterns})
        }}

        pub fn run(year: u32, day: u32, input: &str) -> bool {{
            match (year, day) {{
                {match_arms}
                _ => false,
            }}
        }}"
    );

    fs::write(Path::new(&out_dir).join("solutions.rs"), generated).unwrap();
}
