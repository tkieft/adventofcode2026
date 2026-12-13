use std::{cmp, collections::HashSet};

struct Forest {
    size: i64,              // assume square input
    trees: Vec<(i64, i64)>, // in row-major order
    tree_set: HashSet<(i64, i64)>,
}

fn main() {
    let input = include_str!("../../input/day03.txt");
    let forest = parse(input);
    println!("Part 1: {}", part1(&forest));
    println!("Part 2: {}", part2(&forest));
}

fn parse(input: &str) -> Forest {
    let size = input.lines().count();
    let mut forest = Forest {
        size: size as i64,
        trees: Vec::new(),
        tree_set: HashSet::new(),
    };
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                let tree = (x as i64, y as i64);
                forest.trees.push(tree);
                forest.tree_set.insert(tree);
            }
        }
    }
    forest
}

fn part1(forest: &Forest) -> u64 {
    let mut square_count: u64 = 0;

    // Brute force: For each tree, expand rightward and downward within bounds and determine if a
    // square exists
    for &(x, y) in &forest.trees {
        // Bounded by how much of the grid is left rightwards / downwards
        for i in 1..cmp::min(forest.size - y, forest.size - x) {
            if forest.tree_set.contains(&(x, y + i))
                && forest.tree_set.contains(&(x + i, y))
                && forest.tree_set.contains(&(x + i, y + i))
            {
                square_count += 1;
            }
        }
    }

    square_count
}

fn part2(forest: &Forest) -> u64 {
    let mut square_count: u64 = 0;

    for (i, &(x1, y1)) in forest.trees.iter().enumerate() {
        for &(x2, y2) in &forest.trees[i + 1..] {
            // Only consider pairs where tree 2 is rightwards and equal or downwards of tree 1 so
            // that we don't double-count. Note that `trees` is stored in row-major order, so y2
            // is always >= y1. We leave the condition here for clarity.
            if x2 > x1 && y2 >= y1 {
                // The edge vector
                let (dx, dy) = (x2 - x1, y2 - y1);
                // (-dy, dx) is the edge vector rotated 90º - apply it to each tree
                // note that this is a clockwise rotation, since y increases downwards
                let tree3 = (x1 - dy, y1 + dx);
                let tree4 = (x2 - dy, y2 + dx);
                if forest.tree_set.contains(&tree3) && forest.tree_set.contains(&tree4) {
                    square_count += 1;
                }
            }
        }
    }

    square_count
}

#[cfg(test)]
mod tests {
    use super::*;

    // (map, expected number of squares)
    const EXAMPLES_PART1: [(&str, u64); 10] = [
        // "each of these small maps contains one square"
        (
            "\
#...#
.....
.....
.....
#...#",
            1,
        ),
        (
            "\
.#..#
.....
.....
.#..#
.....",
            1,
        ),
        (
            "\
.....
.....
.##..
.##..
.....",
            1,
        ),
        (
            "\
#.###
.##.#
##.##
.#.#.
.##.#",
            1,
        ),
        // "these maps each contain two squares"
        (
            "\
#..#
.##.
.##.
#..#",
            2,
        ),
        (
            "\
#...#
.....
..#.#
.....
#.#.#",
            2,
        ),
        (
            "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            2,
        ),
        (
            "\
.##..
.##.#
.....
#.##.
..##.",
            2,
        ),
        // "5 squares (four small and one large)"
        (
            "\
#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        ),
        // "30 squares"
        (
            "\
#####
#####
#####
#####
#####",
            30,
        ),
    ];

    // (map, expected number of squares, any rotation)
    const EXAMPLES_PART2: [(&str, u64); 8] = [
        // "these maps each contain one square"
        (
            "\
#...#
.....
.....
.....
#...#",
            1,
        ),
        (
            "\
.#...
....#
.....
#....
...#.",
            1,
        ),
        (
            "\
..#..
.....
#...#
.....
..#..",
            1,
        ),
        (
            "\
....#..
.......
#......
.......
......#
.......
..#....",
            1,
        ),
        // "these maps each contain 6 squares (four small, a medium, and a large)"
        (
            "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            6,
        ),
        (
            "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            6,
        ),
        // "this map contains 5 squares"
        (
            "\
#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        ),
        // "this map contains 196 squares"
        (
            "\
#######
#######
#######
#######
#######
#######
#######",
            196,
        ),
    ];

    #[test]
    fn examples_part1() {
        for (i, (input, square_count)) in EXAMPLES_PART1.into_iter().enumerate() {
            let forest = parse(input);
            assert_eq!(part1(&forest), square_count, "Example {} failed", i + 1);
        }
    }

    #[test]
    fn examples_part2() {
        for (i, (input, square_count)) in EXAMPLES_PART2.into_iter().enumerate() {
            let forest = parse(input);
            assert_eq!(part2(&forest), square_count, "Example {} failed", i + 1);
        }
    }
}
