mod input;
mod session;

mod solutions {
    include!(concat!(env!("OUT_DIR"), "/solutions.rs"));
}

mod commands;

use std::process::ExitCode;

fn main() -> ExitCode {
    // Read argument string, looking for 202507 format
    let mut args = std::env::args().skip(1);

    // No argument found
    let Some(arg) = args.next() else {
        eprintln!("error: missing required argument: YYYYDD");
        eprintln!("Usage:");
        eprintln!("  cargo run -- <YYYYDD>");
        eprintln!("  cargo run -- create <YYYYDD>");
        eprintln!("Try 'cargo run -- --help' for more information.");
        //std::process::exit(2);
        return ExitCode::from(2);
    };

    // Help information
    if arg == "--help" || arg == "-h" {
        println!("Usage:");
        println!("  cargo run -- <YYYYDD>");
        println!("  cargo run -- create <YYYYDD>");
        println!();
        println!("Commands:");
        println!("  create <YYYYDD>  Create a new solution file");
        println!();
        println!("Run an Advent of Code solution for the given year and day.");
        println!();
        println!("Arguments:");
        println!("  <YYYYDD>  Puzzle year and day, for example 202513");
        println!();
        println!("Options:");
        println!("  -h, --help  Print help information");
    }

    // Command dispatch
    if arg == "create" {
        let Some(puzzle) = args.next() else {
            eprintln!("error: missing puzzle identifier");
            eprintln!("Usage: cargo run -- create <YYYYDD>");
            std::process::exit(2);
        };

        return match crate::commands::create(&puzzle) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        };
    }

    // Verify that the argumewnt is a string of digits and has the correct length.
    // Require a six-digit YYYYDD argument before using it to select a day.
    if arg.len() != 6 || !arg.chars().all(|c| c.is_ascii_digit()) {
        eprintln!("Invalid format. Expected YYYYDD (e.g. 202513).");
        std::process::exit(1);
    }

    // Parse the argument into a year and day.
    let puzzle: u32 = arg.parse().expect("Invalid puzzle format");

    // Split the puzzle into year and day.
    let year = puzzle / 100;
    let day = puzzle % 100;

    // AoC 2025 and later have 12 days; earlier years have up to 25.
    let max_day = if year < 2025 { 25 } else { 12 };

    // AoC 2025 and later have 12 days; earlier years have up to 25.
    if !(1..=max_day).contains(&day) {
        eprintln!("Invalid day: {day:02}. Day must be between 01 and {max_day:02}.");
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

    return ExitCode::SUCCESS;
}
