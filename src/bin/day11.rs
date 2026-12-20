use std::{fmt, num::ParseIntError, ops::Range, str::FromStr, sync::LazyLock};

use regex::Regex;

fn main() {
    let input = include_str!("../../input/day11.txt");
    let program = parse(input);
    println!("Part 1: {}", part1(&program));
    println!("Part 2: {}", part2(&program));
}

fn part1(program: &[Instruction]) -> i64 {
    run(program, 2026)
}

fn part2(program: &[Instruction]) -> i64 {
    let ranges = run_backward(program, 2026);
    ranges.iter().map(|r| r.end - r.start).sum()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ParseInstructionError;

impl From<ParseIntError> for ParseInstructionError {
    fn from(_: ParseIntError) -> Self {
        ParseInstructionError
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Add(i64),
    Sub(i64),
}

impl Op {
    fn execute(&self, acc: i64) -> i64 {
        match self {
            Op::Add(operand) => acc + operand,
            Op::Sub(operand) => operand - acc,
        }
    }

    fn execute_reverse(&self, acc: &Range<i64>) -> Range<i64> {
        match self {
            Op::Add(operand) => (acc.start - operand)..(acc.end - operand),
            // Because we negate the endpoints, we need to flip the range and shift by 1
            Op::Sub(operand) => (operand - acc.end + 1)..(operand - acc.start + 1),
        }
    }
}

impl FromStr for Op {
    type Err = ParseInstructionError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        static RE_ADD: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^acc = acc \+ (.+)$").unwrap());
        static RE_SUB: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^acc = (.+) - acc$").unwrap());

        if let Some(caps) = RE_ADD.captures(s) {
            Ok(Self::Add(caps[1].parse()?))
        } else if let Some(caps) = RE_SUB.captures(s) {
            Ok(Self::Sub(caps[1].parse()?))
        } else {
            Err(ParseInstructionError)
        }
    }
}

impl fmt::Display for Op {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Op::Add(operand) => write!(f, "acc = acc + {}", operand),
            Op::Sub(operand) => write!(f, "acc = {} - acc", operand),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Comparison {
    Greater,
    Less,
}

impl FromStr for Comparison {
    type Err = ParseInstructionError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "<" => Ok(Self::Less),
            ">" => Ok(Self::Greater),
            _ => Err(ParseInstructionError),
        }
    }
}

impl fmt::Display for Comparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Comparison::Greater => write!(f, ">"),
            Comparison::Less => write!(f, "<"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Condition {
    comparison: Comparison,
    value: i64,
}

impl Condition {
    fn new(comparison: Comparison, value: i64) -> Self {
        Condition { comparison, value }
    }

    fn evaluate(&self, acc: i64) -> bool {
        match self.comparison {
            Comparison::Greater => acc > self.value,
            Comparison::Less => acc < self.value,
        }
    }

    fn range_cutpoint(&self) -> i64 {
        match self.comparison {
            Comparison::Greater => self.value + 1,
            Comparison::Less => self.value,
        }
    }

    /// Returns the part of the provided range that would be passed through without triggering this
    /// condition
    fn noop_range(&self, range: &Range<i64>) -> Range<i64> {
        let (lower, higher) = split_range(range, self.range_cutpoint());
        match self.comparison {
            Comparison::Greater => lower, // <=
            Comparison::Less => higher,   // >=
        }
    }

    /// Returns the part of the provided range that would trigger this condition
    fn triggering_range(&self, range: &Range<i64>) -> Range<i64> {
        let (lower, higher) = split_range(range, self.range_cutpoint());
        match self.comparison {
            Comparison::Greater => higher,
            Comparison::Less => lower,
        }
    }
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.comparison, self.value)
    }
}

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Op(Op),
    If(Condition, Op),
}

impl Instruction {
    fn execute(&self, acc: i64) -> i64 {
        match self {
            Instruction::If(condition, op) => {
                if condition.evaluate(acc) {
                    op.execute(acc)
                } else {
                    acc
                }
            }
            Instruction::Op(op) => op.execute(acc),
        }
    }

    fn execute_reverse(&self, accs: &[Range<i64>]) -> Vec<Range<i64>> {
        match self {
            Instruction::If(condition, op) => accs
                .iter()
                .flat_map(|acc| {
                    let noop_range = condition.noop_range(acc);

                    let before = op.execute_reverse(acc);
                    let triggering_range = condition.triggering_range(&before);

                    [noop_range, triggering_range]
                        .into_iter()
                        .filter(|r| !r.is_empty())
                })
                .collect(),
            Instruction::Op(op) => accs.iter().map(|acc| op.execute_reverse(acc)).collect(),
        }
    }
}

impl FromStr for Instruction {
    type Err = ParseInstructionError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        static RE_IF: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^(.*) if acc ([<>]) (.+)$").unwrap());

        if let Some(caps) = RE_IF.captures(s) {
            Ok(Instruction::If(
                Condition::new(caps[2].parse()?, caps[3].parse()?),
                caps[1].parse()?,
            ))
        } else {
            Ok(Instruction::Op(s.parse()?))
        }
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instruction::If(condition, op) => write!(f, "{} if acc {}", op, condition),
            Instruction::Op(op) => write!(f, "{}", op),
        }
    }
}

fn run(program: &[Instruction], initial: i64) -> i64 {
    program
        .iter()
        .fold(initial, |acc, instruction| instruction.execute(acc))
}

/// Compute a set of ranges that, when any number in them is run through the program, would
/// generate the `acc` value as a result
fn run_backward(program: &[Instruction], acc: i64) -> Vec<Range<i64>> {
    // Create a single-element range to start
    #[allow(clippy::single_range_in_vec_init)]
    let mut accs = vec![acc..acc + 1];
    for instruction in program.iter().rev() {
        accs = instruction.execute_reverse(&accs);
        accs = merge_ranges(accs);
    }
    accs
}

fn split_range(range: &Range<i64>, cutpoint: i64) -> (Range<i64>, Range<i64>) {
    let mid = cutpoint.clamp(range.start, range.end);
    (range.start..mid, mid..range.end)
}

fn merge_ranges(mut ranges: Vec<Range<i64>>) -> Vec<Range<i64>> {
    ranges.sort_unstable_by_key(|r| r.start);

    let Some((first, rest)) = ranges.split_first() else {
        return Vec::new();
    };

    let mut result = Vec::new();
    let mut current = first.clone();

    for range in rest {
        if range.start <= current.end {
            current = current.start..range.end.max(current.end);
        } else {
            result.push(current);
            current = range.clone();
        }
    }
    result.push(current);

    result
}

fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<_, _>>()
        .expect("instruction parsing failed")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let input = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";
        let program = parse(input);
        assert_eq!(part1(&program), 3545);
        assert_eq!(part2(&program), 40);
    }
}
