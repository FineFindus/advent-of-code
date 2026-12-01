use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<u32> {
    let counts = input
        .lines()
        .flat_map(|line| line.parse::<u32>().ok())
        .fold(HashMap::new(), |mut acc, v| {
            acc.entry(v)
                .and_modify(|counter| *counter += 1)
                .or_insert(1);
            acc
        });

    let mut sorted_ids = counts.iter().collect::<Vec<_>>();
    sorted_ids.sort_unstable_by_key(|&(_id, count)| count);

    sorted_ids
        .iter()
        .map(|&(id, _count)| Some(*id))
        .rev()
        .take(3)
        .product()
}

pub fn part_two(input: &str) -> Option<u32> {
    let counts = input
        .lines()
        .flat_map(|line| line.parse::<u32>().ok())
        .fold(HashMap::new(), |mut acc, v| {
            acc.entry(v)
                .and_modify(|counter| *counter += 1)
                .or_insert(1);
            acc
        });

    let mut sorted_ids = counts.iter().collect::<Vec<_>>();
    sorted_ids.sort_unstable_by_key(|&(_id, count)| count);

    sorted_ids
        .iter()
        .map(|&(id, _count)| Some(*id))
        .take(3)
        .product()
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/01.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/01.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some(186276));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), Some(193050));
    }
}
