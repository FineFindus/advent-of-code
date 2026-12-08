pub fn part_one(input: &str) -> Option<String> {
    let mut lines = input.lines();
    let seed = lines.next()?.trim_prefix("Seed: ");
    let start: usize = lines.next()?.trim_prefix("Password start: ").parse().ok()?;
    let length: usize = lines
        .next()?
        .trim_prefix("Password length: ")
        .parse()
        .ok()?;

    let mut generator = String::with_capacity(length + start);
    generator.push_str(seed);

    let mut n = 0;
    loop {
        if generator.len() > start + length {
            break;
        }

        let expand = generator[n..(2 * n) + 1].to_string();
        generator.extend(expand.chars().rev());

        n += 1;
    }

    let password = generator[(start - 1)..(start - 1 + length)].to_string();
    Some(password)
}

pub fn part_two(_input: &str) -> Option<u32> {
    None
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/08.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/08.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), None);
    }
}
