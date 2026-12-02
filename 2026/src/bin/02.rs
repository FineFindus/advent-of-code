use std::collections::HashMap;

fn compute_distance(input: &str, mut current_pos: char) -> u32 {
    let mut distance = 0;

    let mut waypoints = input.chars();
    let mut target = waypoints.next().unwrap();

    let clone = current_pos;
    for char in "roygbv".chars().cycle().skip_while(|&c| c != clone) {
        if char == target && current_pos != char {
            let Some(next) = waypoints.next() else {
                break;
            };
            target = next;
        }
        current_pos = char;
        distance += 1;
    }
    distance
}

pub fn part_one(input: &str) -> Option<u32> {
    Some(compute_distance(input.trim(), 'r'))
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut total_distance = 0;
    let mut counts = input
        .trim()
        .chars()
        .fold(HashMap::with_capacity(512), |mut acc, v| {
            acc.entry(v)
                .and_modify(|counter| *counter += 1)
                .or_insert(1);
            acc
        });

    let mut current_pos = 'r';
    while let Some((waypoint, count, distance)) = counts
        .iter_mut()
        .filter(|(_, count)| **count > 0)
        .map(|(waypoint, count)| {
            (
                waypoint,
                count,
                compute_distance(&waypoint.to_string(), current_pos),
            )
        })
        .max_by_key(|(_, _, distance)| *distance)
    {
        current_pos = *waypoint;
        total_distance += distance + 6 * (*count - 1);
        *count = 0;
    }

    Some(total_distance)
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/02.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/02.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo "), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
