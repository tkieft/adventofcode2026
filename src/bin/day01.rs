use std::{cmp::Reverse, collections::HashMap};

fn main() {
    let input = include_str!("../../input/day01.txt");
    let nums = parse(input);
    println!("Part 1: {}", part1(&nums));
    println!("Part 2: {}", part2(&nums));
}

fn parse(input: &str) -> HashMap<i64, i64> {
    let mut id_freq: HashMap<i64, i64> = HashMap::new();

    for id in input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.parse::<i64>().unwrap())
    {
        *id_freq.entry(id).or_insert(0) += 1;
    }

    id_freq
}

/// Part 1: Returns the product of the 3 highest-frequency ids
fn part1(id_freq: &HashMap<i64, i64>) -> i64 {
    let mut entries: Vec<_> = id_freq.iter().collect();
    entries.sort_by_key(|(_id, count)| Reverse(**count));
    entries.into_iter().take(3).map(|(id, _count)| id).product()
}

/// Part 2: Returns the product of the 3 lowest-frequency ids
fn part2(id_freq: &HashMap<i64, i64>) -> i64 {
    let mut entries: Vec<_> = id_freq.iter().collect();
    entries.sort_by_key(|(_id, count)| **count);
    entries.into_iter().take(3).map(|(id, _count)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn example() {
        let id_freq = parse(EXAMPLE);
        assert_eq!(part1(&id_freq), 186276);
        assert_eq!(part2(&id_freq), 193050);
    }
}
