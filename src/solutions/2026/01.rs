// Advent of Code 2026 - Day 01

use std::collections::HashMap;

pub fn solve_part1(input: &str) -> String {
    get_sorted_ids(input)
        .iter()
        .take(3)
        .map(|(id, _)| *id as usize)
        .product::<usize>()
        .to_string()
}

pub fn solve_part2(input: &str) -> String {
    get_sorted_ids(input)
        .iter()
        .rev()
        .take(3)
        .map(|(id, _)| *id as usize)
        .product::<usize>()
        .to_string()
}

fn get_sorted_ids(input: &str) -> Vec<(u32, usize)> {
    let mut counts: HashMap<u32, usize> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let id: u32 = line.parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();

    sorted.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    sorted
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

    #[test]
    fn part1_example() {
        assert_eq!(solve_part1(SAMPLE_INPUT), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(solve_part2(SAMPLE_INPUT), "193050");
    }
}
