use std::collections::HashSet;

use regex::Regex;

fn main() {
    let input = include_str!("../../input/day05.txt");
    let buttons = parse(input);
    println!("Part 1: {}", part1(&buttons));
    println!("Part 2: {}", part2(&buttons));
}

#[derive(Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn operate(&self, input: u64) -> u64 {
        match self {
            Button::Append(x) => input * 10 + x,
            Button::Multiply(x) => input * x,
            Button::Divide(x) => input / x,
            Button::Replace(from, to) => input.to_string().replace(from, to).parse().unwrap(),
            Button::Octal => format!("{:o}", input).parse().unwrap(),
            Button::Backspace => input / 10, // a single digit becomes 0
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    let mut buttons = Vec::new();

    let re_append = Regex::new(r"^(\d+)$").unwrap();
    let re_multiply = Regex::new(r"^\*(\d+)$").unwrap();
    let re_divide = Regex::new(r"^/(\d+)$").unwrap();
    let re_replace = Regex::new(r"^(\d+)->(\d+)$").unwrap();

    for button in input.split_whitespace() {
        let button = button
            .strip_prefix("[")
            .and_then(|s| s.strip_suffix("]"))
            .expect("Not a button");

        let parsed = match button {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ => {
                if let Some(caps) = re_append.captures(button) {
                    Button::Append(caps[1].parse().unwrap())
                } else if let Some(caps) = re_multiply.captures(button) {
                    Button::Multiply(caps[1].parse().unwrap())
                } else if let Some(caps) = re_divide.captures(button) {
                    Button::Divide(caps[1].parse().unwrap())
                } else if let Some(caps) = re_replace.captures(button) {
                    Button::Replace(caps[1].to_string(), caps[2].to_string())
                } else {
                    panic!("Unknown button [{}]", button)
                }
            }
        };

        buttons.push(parsed);
    }

    buttons
}

fn part1(buttons: &[Button]) -> u64 {
    let mut nums: HashSet<u64> = HashSet::new();

    for b1 in buttons {
        for b2 in buttons {
            for b3 in buttons {
                nums.insert(b3.operate(b2.operate(b1.operate(0))));
            }
        }
    }

    nums.iter().sum()
}

fn part2(buttons: &[Button]) -> u64 {
    let mut nums: HashSet<u64> = HashSet::new();
    let mut queue: Vec<(u64, &Button)> = buttons.iter().map(|b| (0, b)).collect();

    while let Some((input, button)) = queue.pop() {
        let output = button.operate(input);
        if output < 10000 && nums.insert(output) {
            queue.extend(buttons.iter().map(|b| (output, b)));
        }
    }

    nums.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let buttons = parse("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(part1(&buttons), 4268);
        assert_eq!(part2(&buttons), 35332647);
    }
}
