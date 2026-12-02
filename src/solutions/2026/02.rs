// Advent of Code 2026 - Day 02

pub fn solve_part1(input: &str) -> String {
    let input = input.trim();

    let colors: &str = "roygbv";
    let mut cursor = 0;
    let mut sum = 0;

    for character in input.chars() {
        let index = colors.chars().position(|c| c == character).unwrap();
        let distance = (index + 6 - cursor) % 6;
        let distance = if distance == 0 { 6 } else { distance };
        cursor = index;
        sum += distance;
    }

    sum.to_string()
}

pub fn solve_part2(input: &str) -> String {
    let order = "rvbgyo";
    let input = input.trim();

    let mut colors: Vec<char> = input.chars().collect();
    colors.sort_by_key(|c| order.find(*c).unwrap());

    solve_part1(&colors.into_iter().collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(solve_part1("obbvb"), "16");
        assert_eq!(solve_part1("roygbv"), "11");
        assert_eq!(solve_part1("vbgyor"), "30");
        assert_eq!(solve_part1("vvvvvv"), "35");
    }

    #[test]
    fn part2_example() {
        assert_eq!(solve_part2("rybryb"), "32"); // rrbbyy
        assert_eq!(solve_part2("vrvbvg"), "33"); // rvvvbg
        assert_eq!(solve_part2("groovyyoyo"), "55"); // rvgyyyoooo
        assert_eq!(solve_part2("roygbvroygbvroygbv"), "103"); // rrrvvvbbbgggyyyooo
    }
}
