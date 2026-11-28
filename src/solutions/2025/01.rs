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

pub fn solve_part2(input: &str) -> String {
    let mut position: i32 = 50;
    let mut password: u32 = 0;

    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (direction, distance) = line.split_at(1);
        let distance: i32 = distance.parse().unwrap();

        let (first_zero, new_position) = match direction {
            "L" => (position, (position - distance).rem_euclid(100)),
            "R" => (100 - position, (position + distance).rem_euclid(100)),
            _ => panic!("Invalid direction: {direction}"),
        };

        let first_zero = if first_zero == 0 { 100 } else { first_zero };

        if distance >= first_zero {
            password += (1 + (distance - first_zero) / 100) as u32;
        }

        position = new_position;
    }

    password.to_string()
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
        assert_eq!(solve_part2(EXAMPLE), "6");
    }
}
