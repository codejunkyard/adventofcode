mod input;
mod session;

mod solutions {
    include!(concat!(env!("OUT_DIR"), "/solutions.rs"));
}

fn main() {
    let arg = std::env::args().nth(1).expect("Usage: cargo run -- YYYYDD");

    if arg.len() != 6 || !arg.chars().all(|c| c.is_ascii_digit()) {
        eprintln!("Invalid format. Expected YYYYDD (e.g. 202513).");
        std::process::exit(1);
    }

    let puzzle: u32 = arg.parse().expect("Invalid puzzle format");

    let year = puzzle / 100;
    let day = puzzle % 100;

    if !(1..=25).contains(&day) {
        eprintln!("Invalid day: {day:02}. Day must be between 01 and 25.");
        std::process::exit(1);
    }

    // Check that the solution exists before doing any network work.
    if !solutions::exists(year, day) {
        eprintln!("No solution found for {year} day {day:02}");
        std::process::exit(1);
    }

    // Fetch the puzzle input.
    let puzzle_input = match input::fetch_input(year, day) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("Failed to fetch puzzle input: {error}");
            std::process::exit(1);
        }
    };

    // Execute the solution.
    let part1 = solutions::run_part1(year, day, &puzzle_input);
    let part2 = solutions::run_part2(year, day, &puzzle_input);

    println!("Day {day} - Advent of Code {year}");
    println!("- Part 1: {part1}");
    println!("- Part 2: {part2}");
}
