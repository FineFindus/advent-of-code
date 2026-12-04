fn matches(target: &[u8], instruction_len: usize) -> bool {
    (0..instruction_len).all(|len| {
        let mut expected = None;

        target[len..]
            .iter()
            .step_by(instruction_len)
            .filter(|char| char != &&b'?')
            .all(|char| match expected {
                None => {
                    expected = Some(*char);
                    true
                }
                Some(expected) if expected != *char => false,
                Some(_) => true,
            })
    })
}

pub fn compute_min_instructions(target: &str) -> Option<u32> {
    (1..=target.len())
        .find(|&len| matches(target.as_bytes(), len))
        .map(|len| len as u32)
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
