use std::collections::VecDeque;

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
    fn parse_buttons(input: &str) -> Vec<Self> {
        input
            .split_whitespace()
            .flat_map(|button| button.strip_circumfix('[', ']'))
            .map(Self::from_str)
            .collect::<Vec<_>>()
    }

    fn from_str(s: &str) -> Self {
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

    fn press(&self, mut value: u32) -> u32 {
        match self {
            Button::Number(n) => value * 10 + n,
            Button::Multiply(n) => value * n,
            Button::Divide(n) => value / n,
            Button::Replace(from, to) => {
                let mut replaced = 0;
                let mut factor = 1;

                while value > 0 {
                    let remainder = value % 10;
                    replaced += factor * if remainder == *from { *to } else { remainder };
                    value /= 10;
                    factor *= 10;
                }

                replaced
            }
            Button::Octal => {
                let mut num = value;
                let mut octal = 0;
                let mut factor = 1;

                while num > 0 {
                    let remainder = num % 8;
                    octal += remainder * factor;
                    num /= 8;
                    factor *= 10;
                }

                octal
            }
            Button::Delete => value / 10,
        }
    }
}

fn press(value: u32, buttons: &[Button], presses_left: usize, numbers: &mut [bool]) {
    if presses_left == 0 {
        return;
    }

    for button in buttons {
        let value = button.press(value);
        numbers[value as usize] = true;

        press(value, buttons, presses_left - 1, numbers);
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let buttons = Button::parse_buttons(input);
    let mut visited = [false; 10_000];
    press(0, &buttons, 3, &mut visited);

    let sum = visited
        .into_iter()
        .enumerate()
        .filter(|v| v.1)
        .map(|v| v.0 as u32)
        .sum();
    Some(sum)
}

pub fn part_two(input: &str) -> Option<u32> {
    let buttons = Button::parse_buttons(input);

    let mut visited = [false; 10_000];
    let mut queue = VecDeque::with_capacity(4096);
    queue.push_back(0);

    let mut sum = 0;
    while let Some(value) = queue.pop_front() {
        sum += value;

        for button in &buttons {
            let new_value = button.press(value);

            if new_value < 10_000 && !visited[new_value as usize] {
                visited[new_value as usize] = true;
                queue.push_back(new_value);
            }
        }
    }

    Some(sum)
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
        assert_eq!(part_two(EXAMPLE), Some(35332647));
    }
}
