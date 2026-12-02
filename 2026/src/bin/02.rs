pub fn part_one(input: &str) -> Option<u32> {
    let mut distance = 0;

    let mut waypoints = input.trim().chars();
    let mut target = waypoints.next().unwrap();

    let mut current_pos = 'r';
    for char in "roygbv".chars().cycle() {
        if char == target && current_pos != char {
            let Some(next) = waypoints.next() else {
                break;
            };
            target = next;
        }
        current_pos = char;
        distance += 1;
    }

    Some(distance)
}

pub fn part_two(_input: &str) -> Option<u32> {
    None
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
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), None);
    }
}
