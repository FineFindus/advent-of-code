#[derive(Debug)]
enum Operand {
    Accumulator,
    Immediate(i64),
}

impl Operand {
    fn parse(input: &str) -> Self {
        if input == "acc" {
            Self::Accumulator
        } else {
            Self::Immediate(input.parse().unwrap())
        }
    }

    fn value(&self, acc: i64) -> i64 {
        match self {
            Operand::Accumulator => acc,
            Operand::Immediate(v) => *v,
        }
    }
}

#[derive(Debug)]
enum Condition {
    GreaterThan(i64),
    LessThan(i64),
}

impl Condition {
    fn parse(comparator: &str, value: &str) -> Self {
        let value = value.parse().unwrap();
        match comparator {
            "<" => Self::LessThan(value),
            ">" => Self::GreaterThan(value),
            _ => unreachable!("Invalid condition"),
        }
    }
}

#[derive(Debug)]
struct Expression {
    a: Operand,
    b: Operand,
    is_addition: bool,
    condition: Option<Condition>,
}

impl Expression {
    fn parse(input: &str) -> Self {
        let mut segments = input.split_whitespace();
        let a = Operand::parse(segments.next().unwrap());
        let is_addition = segments.next() == Some("+");
        let b = Operand::parse(segments.next().unwrap());

        let condition = if segments.next().is_some() {
            segments.next();
            Some(Condition::parse(
                segments.next().unwrap(),
                segments.next().unwrap(),
            ))
        } else {
            None
        };

        Self {
            a,
            b,
            is_addition,
            condition,
        }
    }

    fn evaluate(&self, acc: i64) -> i64 {
        let a = self.a.value(acc);
        let b = self.b.value(acc);
        if self.is_addition { a + b } else { a - b }
    }
}

pub fn part_one(input: &str) -> Option<i64> {
    Some(
        input
            .lines()
            .map(|line| line.trim_prefix("acc = "))
            .map(Expression::parse)
            .fold(2026, |acc, exp| match exp.condition {
                Some(Condition::GreaterThan(v)) if acc > v => exp.evaluate(acc),
                Some(Condition::LessThan(v)) if acc < v => exp.evaluate(acc),
                None => exp.evaluate(acc),
                _ => acc,
            }),
    )
}

pub fn part_two(_input: &str) -> Option<u32> {
    None
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/11.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/11.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some(3545));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), None);
    }
}
