use adventofcode2026::{Coord, gcd};
use regex::Regex;
use std::{
    collections::HashMap,
    ops::{Add, Mul},
};

fn main() {
    let input = include_str!("../../input/day07.txt");
    let equations = parse(input);
    println!("Part 1: {}", part1(&equations));
    println!("Part 2: {}", part2(&equations));
}

fn part1(equations: &[Equation]) -> Coord {
    solve_for("SHOVEL", equations)
}

fn part2(equations: &[Equation]) -> Coord {
    solve_for("X", equations)
}

/// Represents an equation of the form `c1*x1 + c2*x2 + ... + b = 0`
#[derive(Debug, Clone)]
struct Equation {
    variables: HashMap<&'static str, i64>,
    constant: Coord,
}

impl Equation {
    fn new(variables: &[(&'static str, i64)], constant: Coord) -> Self {
        Equation {
            variables: variables.iter().copied().collect(),
            constant,
        }
    }

    fn solve(&self) -> Coord {
        // cx + b = 0  ===>  x = -b / c
        assert_eq!(
            self.variables.len(),
            1,
            "equation can only be solved with one free variable"
        );
        let &coefficient = self.variables.iter().next().unwrap().1;
        debug_assert!(
            self.constant.x % coefficient == 0 && self.constant.y % coefficient == 0,
            "solution is non-integer",
        );
        -self.constant / coefficient
    }
}

fn solve_for(probe: &'static str, equations: &[Equation]) -> Coord {
    let mut equations: Vec<_> = equations.to_vec();
    while let Some(equation) = equations
        .iter()
        .position(|e| !e.variables.is_empty() && !e.variables.contains_key(probe))
        // O(1) removal - order doesn't matter
        .map(|index| equations.swap_remove(index))
    {
        let (k, &v) = equation.variables.iter().next().unwrap();
        equations = equations
            .into_iter()
            .map(|e| {
                if let Some(&coefficient) = e.variables.get(k) {
                    let divisor = gcd(v, coefficient);
                    e * (v / divisor) + equation.clone() * -(coefficient / divisor)
                } else {
                    e
                }
            })
            .collect();
    }
    let Some(probe_equation) = equations
        .iter()
        .find(|e| e.variables.len() == 1 && e.variables.contains_key(probe))
    else {
        panic!("Unsolvable")
    };
    probe_equation.solve()
}

impl Add for Equation {
    type Output = Equation;
    fn add(self, rhs: Self) -> Self::Output {
        let mut variables = self.variables;
        for (k, v) in rhs.variables {
            *variables.entry(k).or_insert(0) += v;
        }
        variables.retain(|_, v| *v != 0);
        Equation {
            variables,
            constant: self.constant + rhs.constant,
        }
    }
}

impl Mul<i64> for Equation {
    type Output = Equation;
    fn mul(self, rhs: i64) -> Self::Output {
        Equation {
            variables: self
                .variables
                .into_iter()
                .map(|(k, v)| (k, v * rhs))
                .collect(),
            constant: self.constant * rhs,
        }
    }
}

fn parse(input: &'static str) -> Vec<Equation> {
    let mut equations = Vec::new();

    let re_at = Regex::new(r"^(\w+) is at (\d+),(\d+)$").unwrap();
    let re_from = Regex::new(r"^(\w+) is ([+-]\d+),([+-]\d+) from (\w+)$").unwrap();
    let re_between = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

    for line in input.lines() {
        equations.push(if let Some(caps) = re_at.captures(line) {
            // At Instruction: dest = coord  ===>  dest - coord = 0
            let (_, [dest, x, y]) = caps.extract();
            Equation::new(
                &[(dest, 1)],
                -Coord::new(x.parse().unwrap(), y.parse().unwrap()),
            )
        } else if let Some(caps) = re_from.captures(line) {
            // From Instruction: dest = coord + src  ===>  dest - coord - src = 0
            let (_, [dest, x, y, src]) = caps.extract();
            Equation::new(
                &[(dest, 1), (src, -1)],
                -Coord::new(x.parse().unwrap(), y.parse().unwrap()),
            )
        } else if let Some(caps) = re_between.captures(line) {
            // Between Instruction: 2n = a + b  ===>  2n - a - b = 0
            let (_, [n, a, b]) = caps.extract();
            Equation::new(&[(n, 2), (a, -1), (b, -1)], Coord::new(0, 0))
        } else {
            panic!("Cannot parse instruction {line}");
        });
    }

    equations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let input = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

        let equations = parse(input);
        assert_eq!(part1(&equations), Coord::new(10185, 13797));
    }
}
