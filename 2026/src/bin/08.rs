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

fn char_at(seed: &str, offset: usize) -> char {
    debug_assert!(seed.is_ascii(), "Seed must only contain ascii characters");
    if offset < seed.len() {
        return seed.as_bytes()[offset] as char;
    }

    // n^2 + n - (offset - 5) * 2
    // a=1   b=1 c
    let c = offset as isize - seed.len() as isize;
    let discriminant = 1 + 4 * c * 2;
    let x1 = (-1 + discriminant.isqrt()) / 2;
    let x2 = (-1 - discriminant.isqrt()) / 2;
    let iteration = x1.max(x2) as usize;

    let start = seed.len() + iteration * (iteration + 1) / 2;
    let pos = offset - start;

    char_at(seed, 2 * iteration - pos)
}

fn generate_password(seed: &str, offset: usize, length: usize) -> String {
    let mut password = String::with_capacity(length);
    for i in offset..offset + length {
        password.push(char_at(seed, i));
    }
    password
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input)?;
    Some(generate_password(seed, start - 1, length))
}

pub fn part_two(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input)?;
    Some(generate_password(seed, start - 1 + 100000000000000, length))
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
        assert_eq!(part_two(EXAMPLE), Some("edebcaac".to_string()));
    }
}
