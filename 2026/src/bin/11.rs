use std::{hint::unreachable_unchecked, ops::Range};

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
struct Instruction {
    a: Operand,
    b: Operand,
    is_addition: bool,
    condition: Option<Condition>,
}

impl Instruction {
    fn from_lines(input: &str) -> impl DoubleEndedIterator<Item = Self> {
        input
            .lines()
            .map(|line| line.trim_prefix("acc = "))
            .map(Instruction::parse)
    }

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

    fn value(&self) -> i64 {
        match (&self.a, &self.b) {
            (Operand::Accumulator, Operand::Immediate(v)) => *v,
            (Operand::Immediate(v), Operand::Accumulator) => *v,
            _ => unsafe {
                unreachable_unchecked();
            },
        }
    }
}

pub fn part_one(input: &str) -> Option<i64> {
    Some(
        Instruction::from_lines(input).fold(2026, |acc, exp| match exp.condition {
            Some(Condition::GreaterThan(bound)) if acc > bound => exp.evaluate(acc),
            Some(Condition::LessThan(bound)) if acc < bound => exp.evaluate(acc),
            None => exp.evaluate(acc),
            _ => acc,
        }),
    )
}

pub fn part_two(input: &str) -> Option<i64> {
    let mut intervals = Vec::with_capacity(131_072);
    intervals.push(2026..2027);
    let mut next = Vec::with_capacity(131_072);

    for instruction in Instruction::from_lines(input).rev() {
        for Range { start, end } in intervals.drain(..) {
            let n = instruction.value();
            let (next_start, next_end) = if instruction.is_addition {
                (start - n, end - n)
            } else {
                (n - (end - 1), n - start + 1)
            };

            match instruction.condition {
                Some(Condition::GreaterThan(bound)) => {
                    next.push(start..end.min(bound + 1));
                    next.push(next_start.max(bound + 1)..next_end);
                }
                Some(Condition::LessThan(bound)) => {
                    next.push(start.max(bound)..end);
                    next.push(next_start..next_end.min(bound));
                }
                None => {
                    next.push(next_start..next_end);
                }
            };
        }

        std::mem::swap(&mut intervals, &mut next);

        intervals.retain(|r| r.start <= r.end);
        intervals.sort_unstable_by_key(|r| r.start);
        intervals.dedup_by(|x, p| {
            if p.end >= x.start {
                p.end = p.end.max(x.end);
                true
            } else {
                false
            }
        });
    }

    Some(
        intervals
            .into_iter()
            .map(|range| range.end - range.start)
            .sum(),
    )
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
        assert_eq!(part_two(EXAMPLE), Some(40));
    }
}
