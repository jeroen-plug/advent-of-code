aoc::solution!(1, "Dusty Shed");

use itertools::Itertools;

pub fn part_1(input: &str) -> Option<u64> {
    Some(
        parse(input)
            .k_largest_by_key(3, |c| c.1)
            .map(|c| c.0)
            .product(),
    )
}

pub fn part_2(input: &str) -> Option<u64> {
    Some(
        parse(input)
            .k_smallest_by_key(3, |c| c.1)
            .map(|c| c.0)
            .product(),
    )
}

fn parse(input: &str) -> impl Iterator<Item = (u64, usize)> {
    input
        .lines()
        .map(|l| l.parse::<u64>().unwrap())
        .counts()
        .into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57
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
76
";

    #[test]
    fn test_part_1() {
        let result = part_1(INPUT);
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_2() {
        let result = part_2(INPUT);
        assert_eq!(result, Some(193050));
    }
}
