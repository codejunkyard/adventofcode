// Advent of Code 2025 - Day 01

pub fn solve_part1(input: &str) -> String {
    let mut position: i32 = 50;
    let mut password: u32 = 0;

    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (direction, distance) = line.split_at(1);
        let distance: i32 = distance.parse().unwrap();

        match direction {
            "L" => position = (position - distance).rem_euclid(100),
            "R" => position = (position + distance).rem_euclid(100),
            _ => panic!("Invalid direction: {direction}"),
        }

        if position == 0 {
            password += 1;
        }
    }

    password.to_string()
}

pub fn solve_part2(_input: &str) -> String {
    "Not implemented".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"L68
L30
R48
L5
R60
L55
L1
L99
R14
L82"#;

    #[test]
    fn part1_example() {
        assert_eq!(solve_part1(EXAMPLE), "3");
    }

    #[test]
    fn part2_example() {
        assert_eq!(solve_part2(EXAMPLE), "");
    }
}
