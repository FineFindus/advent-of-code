use std::collections::HashSet;

pub fn decimal_to_octal(decimal_num: u32) -> String {
    if decimal_num == 0 {
        return "0".to_string();
    }

    let mut num = decimal_num;
    let mut octal = String::new();

    while num > 0 {
        let remainder = num % 8;
        octal.push_str(&remainder.to_string());
        num /= 8;
    }

    // Reverse the string to get the correct octal representation
    octal.chars().rev().collect()
}

#[derive(Debug)]
enum Button {
    Number(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Delete,
}

impl Button {
    fn parse(s: &str) -> Self {
        let mut chars = s.chars();
        match chars.next().unwrap() {
            'o' => Self::Octal,
            'b' => Self::Delete,
            '*' => Self::Multiply(chars.next().unwrap().to_digit(10).unwrap()),
            '/' => Self::Divide(chars.next().unwrap().to_digit(10).unwrap()),
            digit if chars.next() == Some('-') => Self::Replace(
                digit.to_digit(10).unwrap(),
                chars.last().unwrap().to_digit(10).unwrap(),
            ),
            digit => Self::Number(digit.to_digit(10).unwrap()),
        }
    }

    fn press(&self, value: u32) -> u32 {
        match self {
            Button::Number(n) => value * 10 + n,
            Button::Multiply(n) => value * n,
            Button::Divide(n) => value / n,
            Button::Replace(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse::<u32>()
                .unwrap(),
            Button::Octal => decimal_to_octal(value).parse::<u32>().unwrap(),
            Button::Delete => value / 10,
        }
    }
}

fn press(value: u32, buttons: &[Button], presses_left: u8, numbers: &mut HashSet<u32>) {
    if presses_left == 0 {
        return;
    }

    for button in buttons {
        let value = button.press(value);
        numbers.insert(value);

        press(value, buttons, presses_left - 1, numbers);
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let buttons = input
        .split_whitespace()
        .flat_map(|button| button.strip_circumfix('[', ']'))
        .map(Button::parse)
        .collect::<Vec<_>>();
    let mut numbers = HashSet::new();
    press(0, &buttons, 3, &mut numbers);

    Some(numbers.into_iter().sum())
}

pub fn part_two(_input: &str) -> Option<u32> {
    None
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/05.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/05.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some(4268));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), None);
    }
}
