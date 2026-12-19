use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque, hash_map::Entry},
    fmt,
    iter::zip,
};

use adventofcode2026::{Coord, Direction};
use rustc_hash::FxHashMap;

fn main() {
    let input = include_str!("../../input/day10.txt");
    let regions = parse(input);
    let distances_from_shelters: Vec<_> = regions.iter().map(shelter_distances).collect();
    println!("Part 1: {}", part1(&regions, &distances_from_shelters));
    println!("Part 2: {}", part2(&regions, &distances_from_shelters));
}

fn part1(regions: &[Region], distances_from_shelters: &[FxHashMap<Coord, usize>]) -> usize {
    zip(regions, distances_from_shelters)
        .map(|(region, distances)| {
            region
                .tiles
                .iter()
                .filter(|&(_, &t)| t == Tile::Robot)
                .map(|(c, _)| distances[c])
                .sum::<usize>()
        })
        .product()
}

fn part2(regions: &[Region], distances_from_shelters: &[FxHashMap<Coord, usize>]) -> usize {
    zip(regions, distances_from_shelters)
        .map(|(region, distances)| fewest_broadcasts(region, distances))
        .product()
}

fn shelter_distances(region: &Region) -> FxHashMap<Coord, usize> {
    // Multi-source BFS to find the distance to the closest shelter for each open point on the map
    let mut queue = VecDeque::from_iter(
        region
            .tiles
            .iter()
            .filter(|&(_, &t)| t == Tile::Shelter)
            .map(|(&c, _)| c),
    );
    let mut visited: FxHashMap<Coord, usize> =
        FxHashMap::from_iter(queue.iter().copied().map(|c| (c, 0)));

    while let Some(coord) = queue.pop_front() {
        let distance = visited[&coord];
        for adj in coord.adjacent_coords() {
            if region.tiles[&adj] != Tile::Crystal {
                visited.entry(adj).or_insert_with(|| {
                    queue.push_back(adj);
                    distance + 1
                });
            }
        }
    }
    visited
}

fn fewest_broadcasts(region: &Region, distances_from_shelters: &FxHashMap<Coord, usize>) -> usize {
    // A* to find the shortest path that takes all robots to their shelters
    // f(n) = g(n) + h(n)
    // g(n) = path length
    // h(n) = longest distance to shelter = max(distance to shelter for each robot)
    let robots = region
        .tiles
        .iter()
        .filter(|&(_, &t)| t == Tile::Robot)
        .map(|(&c, _)| c)
        .collect::<Vec<_>>();

    let h = |robots: &[Coord]| {
        robots
            .iter()
            .map(|r| distances_from_shelters[r])
            .max()
            .unwrap()
    };

    let mut heap: BinaryHeap<Reverse<(usize, usize, Vec<Coord>)>> = BinaryHeap::new();
    heap.push(Reverse((h(&robots), 0, robots.clone())));
    let mut best_gs: FxHashMap<Vec<Coord>, usize> = FxHashMap::from_iter([(robots, 0)]);

    while let Some(Reverse((_, g, robots))) = heap.pop() {
        if g != best_gs[&robots] {
            // Stale: a cheaper path to this state was found
            continue;
        }
        if robots.iter().all(|c| region.tiles[c] == Tile::Shelter) {
            return g;
        }
        let next_g = g + 1;
        for dir in Direction::ALL {
            let next: Vec<_> = robots
                .iter()
                .map(|&c| {
                    let c_next = c.step(dir);
                    let tile_next = region.tiles[&c_next];
                    if tile_next != Tile::Crystal {
                        c_next
                    } else {
                        c
                    }
                })
                .collect();
            match best_gs.entry(next) {
                Entry::Occupied(mut e) => {
                    let best_g = e.get_mut();
                    if *best_g > next_g {
                        *best_g = next_g;
                        heap.push(Reverse((next_g + h(e.key()), next_g, e.key().clone())));
                    }
                }
                Entry::Vacant(e) => {
                    heap.push(Reverse((next_g + h(e.key()), next_g, e.key().clone())));
                    e.insert(next_g);
                }
            }
        }
    }

    // Didn't find
    panic!("no path found")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Tile {
    const ALL: [Tile; 4] = [Tile::Path, Tile::Crystal, Tile::Robot, Tile::Shelter];

    fn new(c: char) -> Self {
        *Tile::ALL
            .iter()
            .find(|tile| tile.as_char() == c)
            .unwrap_or_else(|| panic!("{c} should be a known tile"))
    }

    fn as_char(&self) -> char {
        match self {
            Tile::Path => '.',
            Tile::Crystal => '#',
            Tile::Robot => '@',
            Tile::Shelter => 'S',
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_char())
    }
}

struct Region {
    size: Coord,
    tiles: FxHashMap<Coord, Tile>,
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..self.size.y {
            for x in 0..self.size.x {
                write!(f, "{}", self.tiles[&Coord::new(x, y)])?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn parse_one(input: &str) -> Region {
    let size = Coord::new(
        input.lines().next().unwrap().len() as i64,
        input.lines().count() as i64,
    );

    let mut tiles: FxHashMap<Coord, Tile> = FxHashMap::default();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            tiles.insert(Coord::new(x as i64, y as i64), Tile::new(c));
        }
    }

    Region { size, tiles }
}

fn parse(input: &str) -> Vec<Region> {
    input.split("\n\n").map(parse_one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

        let regions = parse(input);
        let distances_from_shelters: Vec<_> = regions.iter().map(shelter_distances).collect();
        assert_eq!(part1(&regions, &distances_from_shelters), 48384);
        assert_eq!(part2(&regions, &distances_from_shelters), 11424);
    }
}
