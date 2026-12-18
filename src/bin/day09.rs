use std::{cmp::Reverse, fmt};

use adventofcode2026::{Coord, Direction, Directions};
use itertools::{Either, Itertools};
use rustc_hash::{FxHashMap, FxHashSet};

fn main() {
    let input = include_str!("../../input/day09.txt");
    let mut grid = parse(input);
    println!("Part 1: {}", part1(&mut grid));
    println!("Part 2: {}", part2(&mut grid));
}

fn part1(grid: &mut Grid) -> i64 {
    // Loop until a pass fills no new squares
    loop {
        let mut changed = false;

        // Iterate over the coordinates of all empty tiles
        // We collect into Vec first so we can read and write the grid during iteration
        for coord in grid
            .tiles
            .keys()
            .filter(|k| grid.tiles[k] == Tile::Empty)
            .copied()
            .collect::<Vec<_>>()
        {
            let tiles = possible_tiles(grid, &coord);
            // In Part 1 we are looking for tiles that are fully determined only
            if tiles.len() == 1 {
                grid.tiles.insert(coord, tiles[0]);
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    printing_time(grid)
}

fn part2(grid: &mut Grid) -> i64 {
    let mut empty_regions = find_empty_regions(grid);

    loop {
        let empty_this_pass = empty_regions.len();
        let mut next_empty_regions: Vec<Vec<Coord>> = Vec::new();
        while let Some(region) = empty_regions.pop() {
            if !fill_region(grid, &region) {
                next_empty_regions.push(region);
            }
        }

        if next_empty_regions.is_empty() {
            // Done!
            return printing_time(grid);
        }

        if empty_this_pass == next_empty_regions.len() {
            // Nothing changed this pass
            panic!("No solution found")
        }

        empty_regions = next_empty_regions;
    }
}

/// Returns a Vec representing the empty regions (region as Vec<Coord>), ordered by size descending
fn find_empty_regions(grid: &Grid) -> Vec<Vec<Coord>> {
    let mut seen = FxHashSet::default();
    let mut regions: Vec<Vec<Coord>> = Vec::new();

    for (&start, &tile) in &grid.tiles {
        if tile != Tile::Empty || seen.contains(&start) {
            continue;
        }
        // Flood fill one component from `start`
        let mut region = Vec::new();
        let mut stack = Vec::from([start]);
        seen.insert(start);
        while let Some(cell) = stack.pop() {
            region.push(cell);
            for next in cell.adjacent_coords() {
                if grid.tiles.get(&next).is_some_and(|&t| t == Tile::Empty) && seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        regions.push(region);
    }

    // Smaller regions are more likely to have only one possible fill and will help us narrow the
    // possibilities for larger regions. Sort descending so that we `pop` the smallest regions first
    regions.sort_by_key(|r| Reverse(r.len()));

    regions
}

/// Returns true and fills the grid if the region is fully determined (only one possible fill)
fn fill_region(grid: &mut Grid, region: &[Coord]) -> bool {
    // Backtracking (iterative) DFS over the entire region
    let mut remaining = region.to_vec();
    let start = remaining.pop().expect("region should not be empty");
    let mut stack: Vec<(Coord, Vec<Tile>)> = Vec::from([(start, possible_tiles(grid, &start))]);

    let mut fills: Vec<Vec<(Coord, Tile)>> = Vec::new();

    while let Some((coord, mut tiles)) = stack.pop() {
        // Iterate over all possible tiles for this square
        if let Some(tile) = tiles.pop() {
            // More paths from this square - return it to the top of the stack
            stack.push((coord, tiles));
            grid.tiles.insert(coord, tile);

            if let Some(next) = remaining.pop() {
                // Continue down the tree
                // If possible_tiles is empty, we'll backtrack next iteration
                stack.push((next, possible_tiles(grid, &next)));
            } else {
                // The region is filled. Count the path if it doesn't have cycles
                if validate_path(grid, region) {
                    fills.push(stack.iter().map(|(c, _)| (*c, grid.tiles[c])).collect());
                }
            }
        } else {
            // No more possible tiles to try in this square
            // Backtrack: Reset the tile to empty and push the square back onto the queue
            grid.tiles.insert(coord, Tile::Empty);
            remaining.push(coord);
        }
    }

    match fills.len() {
        1 => {
            // Only one possible valid fill - ship it
            for (c, t) in &fills[0] {
                grid.tiles.insert(*c, *t);
            }
            true
        }
        _ => false,
    }
}

fn validate_path(grid: &Grid, region: &[Coord]) -> bool {
    let full_path_length = grid.size.x as usize * grid.size.y as usize - grid.wall_count;
    let region_set: FxHashSet<Coord> = FxHashSet::from_iter(region.iter().copied());

    let mut visited = FxHashSet::default();

    for start in region {
        if visited.contains(start) {
            // Already visited, skip
            continue;
        }

        let PathWalk {
            reached_empty,
            region_visited,
            length,
        } = follow_path_to_empty(grid, start, &region_set);

        if length == full_path_length {
            // Full path, we're done
            return true;
        } else if !reached_empty {
            // Cycle
            return false;
        } else {
            // Continue checking the other squares in this region that we didn't touch on this path
            visited.extend(region_visited);
        }
    }
    true
}

struct PathWalk {
    reached_empty: bool,
    region_visited: FxHashSet<Coord>,
    length: usize,
}

/// Returns a struct with the result of the path walk (whether we reached another empty region,
/// which coordinates in the current region we visited, and the path length)
fn follow_path_to_empty(grid: &Grid, start: &Coord, region: &FxHashSet<Coord>) -> PathWalk {
    let mut current = *start;
    let mut prev = current;
    let mut region_visited: FxHashSet<Coord> = FxHashSet::from_iter([current]);
    let mut length = 1;

    // Except for the start node, this will only ever return one node that is not where I came from,
    // because the path does not branch
    while let Some(next) = grid.tiles[&current]
        .connections()
        .directions()
        .map(|d| current.step(d))
        .find(|c| prev != *c && start != c)
    {
        length += 1;
        if region.contains(&next) {
            // Keep track of the tiles in this region we've visited, to avoid redoing work
            region_visited.insert(next);
        }
        if grid.tiles[&next] == Tile::Empty {
            // We followed this path to another empty region, it's valid
            return PathWalk {
                reached_empty: true,
                region_visited,
                length,
            };
        }
        // Keep going
        prev = current;
        current = next;
    }

    // The path didn't find another empty region. It's valid if it touched all the non-wall squares
    PathWalk {
        reached_empty: false,
        region_visited,
        length,
    }
}

fn possible_tiles(grid: &Grid, coord: &Coord) -> Vec<Tile> {
    let (filled, empty) = connectable_directions(grid, coord);
    match filled.len() {
        // 0 filled connections - can connect to any 2 empty squares
        0 => empty
            .into_iter()
            .combinations(2)
            .map(|i| Tile::for_directions(i.into_iter().map(Directions::from).collect()))
            .collect(),
        // One filled connection - must connect to that and any unfilled square
        1 => empty
            .into_iter()
            .map(|d| Tile::for_directions(Directions::from(filled[0]) | Directions::from(d)))
            .collect(),
        // 2 filled connections - fully determined (must connect to both)
        2 => vec![Tile::for_directions(
            filled.into_iter().map(Directions::from).collect(),
        )],
        // More than 2 filled connections - unsatisfiable
        _ => Vec::new(),
    }
}

/// Returns a tuple of (filled, empty) directions a tile at `coord` can connect to
fn connectable_directions(grid: &Grid, coord: &Coord) -> (Vec<Direction>, Vec<Direction>) {
    coord
        .adjacent_directions()
        .into_iter()
        .filter(|(d, c)| grid.tiles[c].connections().contains(d.opposite().into()))
        .partition_map(|(d, c)| {
            if grid.tiles[&c].is_filled() {
                Either::Left(d)
            } else {
                Either::Right(d)
            }
        })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Empty,
    Wall,
    Vertical,
    Horizontal,
    CornerF,
    Corner7,
    CornerL,
    CornerJ,
}

impl Tile {
    const ALL: [Tile; 8] = [
        Tile::Empty,
        Tile::Wall,
        Tile::Vertical,
        Tile::Horizontal,
        Tile::CornerF,
        Tile::Corner7,
        Tile::CornerL,
        Tile::CornerJ,
    ];

    fn new(c: char) -> Self {
        *Tile::ALL
            .iter()
            .find(|tile| tile.as_char() == c)
            .unwrap_or_else(|| panic!("{c} should be a known tile"))
    }

    fn is_filled(&self) -> bool {
        !matches!(self, Tile::Empty | Tile::Wall)
    }

    fn for_directions(directions: Directions) -> Self {
        *Tile::ALL
            .iter()
            .find(|t| t.connections() == directions)
            .expect("direction set should match a tile")
    }

    fn as_char(&self) -> char {
        match self {
            Tile::Empty => '.',
            Tile::Wall => '#',
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::CornerF => 'F',
            Tile::Corner7 => '7',
            Tile::CornerL => 'L',
            Tile::CornerJ => 'J',
        }
    }

    fn cost(&self) -> i64 {
        match self {
            Tile::Empty => 0,
            Tile::Wall => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::CornerF => 5,
            Tile::Corner7 => 7,
            Tile::CornerL => 11,
            Tile::CornerJ => 13,
        }
    }

    fn connections(&self) -> Directions {
        match self {
            Tile::Empty => Directions::all(),
            Tile::Wall => Directions::empty(),
            Tile::Vertical => Directions::Up | Directions::Down,
            Tile::Horizontal => Directions::Right | Directions::Left,
            Tile::CornerF => Directions::Right | Directions::Down,
            Tile::Corner7 => Directions::Down | Directions::Left,
            Tile::CornerL => Directions::Up | Directions::Right,
            Tile::CornerJ => Directions::Up | Directions::Left,
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_char())
    }
}

struct Grid {
    size: Coord,
    wall_count: usize, // The wall count, excluding exterior walls
    tiles: FxHashMap<Coord, Tile>,
}

impl Grid {
    fn new(size: Coord, wall_count: usize, tiles: FxHashMap<Coord, Tile>) -> Self {
        Self {
            size,
            wall_count,
            tiles,
        }
    }
}

impl fmt::Display for Grid {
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

fn parse(input: &str) -> Grid {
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
    let wall_count = tiles.iter().filter(|&(_, t)| *t == Tile::Wall).count();

    // Add wall tiles to make the filling algorithm simpler
    for x in [-1, size.x] {
        for y in -1..=size.y {
            tiles.insert(Coord::new(x, y), Tile::Wall);
        }
    }
    for y in [-1, size.y] {
        // No need to duplicate-fill at the corners
        for x in 0..size.x {
            tiles.insert(Coord::new(x, y), Tile::Wall);
        }
    }

    Grid::new(size, wall_count, tiles)
}

/// Returns the printing time in microseconds (the puzzle's answer)
fn printing_time(grid: &Grid) -> i64 {
    grid.tiles
        .iter()
        .map(|(p, tile)| tile.cost() * (1 + p.y + p.x * 1000))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let input = "\
...#..
......
F...F.
L..7..
......
...#..
";
        let larger = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

        let mut input_grid = parse(input);
        let mut larger_grid = parse(larger);
        assert_eq!(part1(&mut input_grid), 290521);
        assert_eq!(part1(&mut larger_grid), 1853455);
        assert_eq!(part2(&mut input_grid), 662985);
        assert_eq!(part2(&mut larger_grid), 2663193);
    }
}
