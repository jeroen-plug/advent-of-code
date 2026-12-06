aoc::solution!(3, "Foggy Forest");

use std::collections::HashSet;

pub fn part_1(input: &str) -> Option<u64> {
    let grid = parse1(input);
    let size = grid.len();
    let mut sum = 0;

    for row in 0..size.saturating_sub(1) {
        for col in 0..size.saturating_sub(1) {
            for offset in 1..(size - row).min(size - col) {
                if grid[row][col]
                    && grid[row + offset][col]
                    && grid[row][col + offset]
                    && grid[row + offset][col + offset]
                {
                    sum += 1;
                }
            }
        }
    }

    Some(sum)
}

pub fn part_2(input: &str) -> Option<u64> {
    let trees = parse2(input);
    let mut remaining: HashSet<_> = trees.iter().copied().collect();
    let mut sum = 0;

    for tree in &trees {
        remaining.remove(tree);
        for target in &remaining {
            // rotated 90°
            let dx = tree.1 - target.1;
            let dy = target.0 - tree.0;
            if remaining.contains(&(tree.0 + dx, tree.1 + dy))
                && remaining.contains(&(target.0 + dx, target.1 + dy))
            {
                sum += 1;
            }
        }
    }

    Some(sum)
}

fn parse1(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

fn parse2(input: &str) -> Vec<(isize, isize)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(x, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(y, tree)| (tree == '#').then_some((x as isize, y as isize)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        #[rustfmt::skip]
        let cases = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#..#\n.....\n.....\n.#..#\n.....", 1),
            (".....\n.....\n.##..\n.##..\n.....", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            ("#..#\n.##.\n.##.\n#..#", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            ("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2),
            (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            ("#####\n#####\n#####\n#####\n#####", 30),
        ];

        for (map, expected) in cases {
            assert_eq!(part_1(map), Some(expected), "map:\n{map}");
        }
    }

    #[test]
    fn test_part_2() {
        #[rustfmt::skip]
        let cases = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            ("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1),
            ("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6),
            ("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            ("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196),
        ];

        for (map, expected) in cases {
            assert_eq!(part_2(map), Some(expected), "map:\n{map}");
        }
    }
}
