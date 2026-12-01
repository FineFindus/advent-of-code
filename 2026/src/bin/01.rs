fn parse_counts(input: &str) -> [u8; 1000] {
    let mut counts = [0; 1000];
    input
        .lines()
        .flat_map(|line| line.parse::<u32>())
        .for_each(|id| counts[id as usize] += 1);
    counts
}

pub fn part_one(input: &str) -> Option<u32> {
    let counts = parse_counts(input);

    let mut first = (0, 0);
    let mut second = (0, 0);
    let mut third = (0, 0);
    for (id, count) in counts.into_iter().enumerate() {
        if count == 0 {
            continue;
        }

        if first.1 < count {
            third = second;
            second = first;
            first = (id, count);
        } else if second.1 < count {
            third = second;
            second = (id, count);
        } else if third.1 < count {
            third = (id, count);
        }
    }

    Some((first.0 * second.0 * third.0) as u32)
}

pub fn part_two(input: &str) -> Option<u32> {
    let counts = parse_counts(input);

    let mut first = (0, u8::MAX);
    let mut second = (0, u8::MAX);
    let mut third = (0, u8::MAX);
    for (id, count) in counts.into_iter().enumerate() {
        if count == 0 {
            continue;
        }

        if first.1 > count {
            third = second;
            second = first;
            first = (id, count);
        } else if second.1 > count {
            third = second;
            second = (id, count);
        } else if third.1 > count {
            third = (id, count);
        }
    }

    Some((first.0 * second.0 * third.0) as u32)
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
