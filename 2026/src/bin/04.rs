fn matches(target: &str, instructions: &[Option<char>]) -> bool {
    target
        .chars()
        .zip(instructions.iter().cycle())
        .all(|(target, instruction)| target == '?' || Some(target) == *instruction)
}

pub fn compute_min_instructions(target: &str) -> Option<u32> {
    for len in 1..=target.len() {
        let mut instructions = vec![None; len];

        for (i, char) in target.chars().enumerate() {
            if char == '?' {
                continue;
            }

            let instruction = &mut instructions[i % len];
            if instruction.is_none() {
                *instruction = Some(char);
            }
        }

        if matches(target, &instructions) {
            return Some(len as u32);
        }
    }

    None
}

pub fn part_one(input: &str) -> Option<u32> {
    input.lines().map(compute_min_instructions).sum()
}

pub fn part_two(input: &str) -> Option<u32> {
    compute_min_instructions(&input.lines().collect::<Vec<_>>().join(""))
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/04.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/04.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some(16));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_two("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
            Some(16)
        );
    }
}
