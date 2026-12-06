aoc::solution!(2, "Fulminating Farmland");

use itertools::Itertools;

pub fn part_1(input: &str) -> Option<i64> {
    Some(distance(parse(input)))
}

pub fn part_2(input: &str) -> Option<i64> {
    Some(distance(parse(input).sorted().rev()))
}

fn distance(program: impl Iterator<Item = i64>) -> i64 {
    let mut sum = 0;
    let mut current = 0;

    for next in program {
        let d = next - current;
        sum += if d > 0 { d } else { 6 + d };
        current = next;
    }

    sum
}

fn parse(input: &str) -> impl Iterator<Item = i64> {
    input.chars().filter_map(|c| match c {
        'r' => Some(6),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1("roygbv"), Some(11));
        assert_eq!(part_1("vbgyor"), Some(30));
        assert_eq!(part_1("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("vrvbvg"), Some(33));
        assert_eq!(part_2("groovyyoyo"), Some(55));
        assert_eq!(part_2("roygbvroygbvroygbv"), Some(103));
    }
}
