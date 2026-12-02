fn compute_distance(input: &str, current_pos: char) -> u32 {
    let mut waypoints = "roygbv"
        .chars()
        .cycle()
        .skip_while(|c| *c != current_pos)
        .skip(1);

    input
        .chars()
        .map(|next| waypoints.position(|waypoint| waypoint == next).unwrap() as u32 + 1)
        .sum()
}

pub fn part_one(input: &str) -> Option<u32> {
    Some(compute_distance(input.trim(), 'r'))
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut total_distance = 0;
    let mut counter = [0; 256];
    input
        .trim()
        .chars()
        .for_each(|id| counter[id as usize] += 1);

    let mut current_pos = 'r';
    while let Some((waypoint, count, distance)) = "roygbv"
        .chars()
        .map(|waypoint| (waypoint, counter[waypoint as usize]))
        .filter(|(_w, count)| *count > 0)
        .map(|(waypoint, count)| {
            (
                waypoint,
                count,
                compute_distance(&waypoint.to_string(), current_pos),
            )
        })
        .max_by_key(|(_, _, distance)| *distance)
    {
        current_pos = waypoint;
        total_distance += distance + 6 * (count - 1);
        counter[waypoint as usize] = 0;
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
