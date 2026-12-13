use std::iter::zip;

fn main() {
    let input = include_str!("../../input/day04.txt");
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> u64 {
    input.lines().map(instructions).sum()
}

fn part2(input: &str) -> u64 {
    instructions(&input.lines().collect::<String>())
}

/// Returns the number of instructions: the length of the shortest repeating
/// pattern consistent with the barcode, where `?` matches anything.
fn instructions(barcode: &str) -> u64 {
    // Try successively larger needles
    for needle_size in 1..barcode.len() {
        let (needle, haystack) = barcode.as_bytes().split_at(needle_size);
        if matches(haystack, needle) {
            return needle_size as u64;
        }
    }

    // Either a zero-length barcode, or the shortest repeating pattern is the full barcode
    barcode.len() as u64
}

fn matches(haystack: &[u8], needle: &[u8]) -> bool {
    let mut pattern = needle.to_vec();

    // Determine if each chunk of the haystack matches the pattern
    for chunk in haystack.chunks(needle.len()) {
        for (p, &c) in zip(pattern.iter_mut(), chunk) {
            match (*p, c) {
                (_, b'?') => {}        // chunk byte is free, nothing to do
                (b'?', _) => *p = c,   // pattern byte is unbound: bind it
                (a, b) if a == b => {} // already agree
                _ => return false,     // conflict
            }
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(instructions("rgbrgbrgbr"), 3);
        assert_eq!(instructions("?rv"), 2);
        assert_eq!(instructions("o??v???y"), 5);
        assert_eq!(instructions("??bg?v??"), 4);
        assert_eq!(instructions("??b?????"), 1);
        assert_eq!(instructions("???"), 1);
        assert_eq!(
            instructions("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
            16
        );
    }
}
