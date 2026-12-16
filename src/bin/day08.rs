use std::ops::Range;

const PART_2_INCREASE: usize = 100_000_000_000_000;

fn main() {
    let input = include_str!("../../input/day08.txt");
    let (seed, start_index, length) = parse(input);
    println!("Part 1: {}", solve(seed, start_index, length));
    println!(
        "Part 2: {}",
        solve(seed, start_index + PART_2_INCREASE, length)
    );
}

fn solve(seed: &str, start_index: usize, length: usize) -> String {
    let mut buffer: Vec<u8> = seed.bytes().collect();

    // Calculate how many steps we would need to produce the full password
    let total_steps = calculate_n(start_index + length - seed.len());

    // However, we don't need to generate the full password. We just need to generate prefix_len
    // characters, as the full password is derived from that prefix and appended
    let prefix_len = 2 * total_steps - 1;

    // The number of steps needed to generate prefix_len
    let prefix_steps = calculate_n(prefix_len - seed.len());

    // We go through the full generation for `prefix_steps` steps
    for step in 1..=prefix_steps {
        let buffer_len = buffer.len();
        buffer.extend_from_within(step_range(step));
        buffer[buffer_len..].reverse();
    }

    // Now we assemble the password as each chunk is reversed separately
    let mut password: Vec<u8> = Vec::new();

    // Start on the step that generates enough characters to get the first one
    let mut step = calculate_n(start_index + 1 - seed.len());
    while password.len() < length {
        // How many characters in the full buffer we would've generated after `step - 1`
        let full_buffer_len = seed.len() + consecutive_integer_sum(step - 1);
        // Find the start index within this step (bounded to 0, if this step starts in the middle
        // of the password)
        let step_start_index = start_index.saturating_sub(full_buffer_len);
        password.extend(buffer[step_range(step)].iter().rev().skip(step_start_index));
        step += 1
    }

    // We might have ended up with more characters than we need, cut to size at this point
    // Easier than trimming above
    password.truncate(length);

    String::from_utf8(password).unwrap()
}

/// Returns the n needed (according to the consecutive integer sum formula below) to produce
/// at least `sum`. We use isqrt as an approximate starting value
fn calculate_n(sum: usize) -> usize {
    let mut n = (sum * 2).isqrt();
    while consecutive_integer_sum(n) < sum {
        n += 1
    }
    n
}

/// Returns the sum of adding consecutive integers in [1, n]
fn consecutive_integer_sum(n: usize) -> usize {
    n * (n + 1) / 2
}

fn step_range(step: usize) -> Range<usize> {
    step - 1..2 * step - 1
}

fn parse(input: &str) -> (&str, usize, usize) {
    let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);

    let seed = values.next().unwrap();
    let start = values.next().unwrap().parse::<usize>().unwrap();
    let length = values.next().unwrap().parse().unwrap();

    // start given in the input is 1-indexed; we transform to 0-indexed
    (seed, start - 1, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let input = "\
Seed: abcde
Password start: 60
Password length: 8
";
        let (seed, start_index, length) = parse(input);
        assert_eq!(solve(seed, start_index, length), "dceacbed");
        assert_eq!(
            solve(seed, start_index + PART_2_INCREASE, length),
            "edebcaac"
        );
    }
}
