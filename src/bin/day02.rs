use std::collections::HashMap;
use std::iter;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const NUM_COLORS: i64 = COLORS.len() as i64;

fn main() {
    let program = include_str!("../../input/day02.txt").trim();

    println!("Part 1: {}", part1(program));
    println!("Part 2: {}", part2(program));
}

fn part1(program: &str) -> i64 {
    let mut total_distance: i64 = 0;
    let mut current = COLORS[0];

    for c in program.chars() {
        total_distance += distance(current, c);
        current = c;
    }

    total_distance
}

fn part2(program: &str) -> i64 {
    let mut frequencies: HashMap<char, i64> = HashMap::new();
    for c in program.chars() {
        *frequencies.entry(c).or_insert(0) += 1;
    }

    let mut total_distance: i64 = 0;
    let mut current = COLORS[0];

    // Start at the first element and walk backwards, circularly
    let (first, rest) = COLORS.split_first().unwrap();
    let walk_order = iter::once(first).chain(rest.iter().rev());
    for &c in walk_order {
        let frequency = frequencies.get(&c).copied().unwrap_or(0);
        if frequency > 0 {
            total_distance += distance(current, c) + (frequency - 1) * NUM_COLORS;
            current = c;
        }
    }

    total_distance
}

fn distance(from: char, to: char) -> i64 {
    let distance = (position(to) - position(from)).rem_euclid(NUM_COLORS);
    if distance == 0 { NUM_COLORS } else { distance }
}

fn position(c: char) -> i64 {
    COLORS.iter().position(|&x| x == c).expect("unknown color") as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
