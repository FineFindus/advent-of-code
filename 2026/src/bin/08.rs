fn parse_input(input: &str) -> Option<(&str, usize, usize)> {
    let mut lines = input.lines();
    let seed = lines.next()?.trim_prefix("Seed: ");
    let start: usize = lines.next()?.trim_prefix("Password start: ").parse().ok()?;
    let length: usize = lines
        .next()?
        .trim_prefix("Password length: ")
        .parse()
        .ok()?;
    Some((seed, start, length))
}

fn generate_password(seed: &str, offset: usize, length: usize) -> String {
    let mut generator = String::with_capacity(offset + length);
    generator.push_str(seed);

    let mut n = 0;
    loop {
        if generator.len() > offset + length {
            break;
        }

        let expand = generator[n..(2 * n) + 1].to_string();
        generator.extend(expand.chars().rev());

        n += 1;
    }

    generator[offset..(offset + length)].to_string()
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input)?;
    Some(generate_password(seed, start - 1, length))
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
