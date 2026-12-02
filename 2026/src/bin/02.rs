use std::hint::unreachable_unchecked;

fn compute_distance(input: &str, current_pos: char) -> u32 {
    let waypoints = |v| match v {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unsafe { unreachable_unchecked() },
    };

    let step_size = |current: u8, next: u8| -> i32 {
        let delta = waypoints(next) - waypoints(current);
        if delta <= 0 { delta + 6 } else { delta }
    };

    let mut distance = step_size(current_pos as u8, input.as_bytes()[0]);
    for [current, next] in input.as_bytes().array_windows() {
        distance += step_size(*current, *next);
    }
    distance as u32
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
