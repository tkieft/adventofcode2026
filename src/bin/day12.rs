//! Glossary
//! - tile:  one cell of the final map (path or wall). The smallest unit.
//! - room:  a room *type* (T, 9, 2, t) with a template and recursive / mundane layouts
//! - slot:  one cell of a recursive template, names a room
//! - block: one occurrence of a room at some level, a square region of tiles
//! - level: 0 = the whole map; each level deeper has blocks `room_width` times smaller.

use std::{
    collections::{VecDeque, hash_map::Entry},
    str::FromStr,
};

use adventofcode2026::{Coord, Direction, Directions};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

const LEVELS: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct CacheKey {
    room_id: u8,
    relative_entry: Coord,
    level: u32,
}

impl CacheKey {
    fn new(room_id: u8, relative_entry: Coord, level: u32) -> Self {
        CacheKey {
            room_id,
            relative_entry,
            level,
        }
    }
}

type Exits = Vec<(Coord, usize)>;
type Cache = FxHashMap<CacheKey, Exits>;

fn main() {
    let input = include_str!("../../input/day12.txt");
    let workshop = input.parse::<Workshop>().expect("should be workshop");
    println!("Part 1: {}", part1(&workshop));
}

fn part1(workshop: &Workshop) -> usize {
    // Build up all lowest-cost paths recursively from the bottom level
    let mut cache: Cache = FxHashMap::default();
    let starting_block = workshop.starting_block();

    // Base case: mundane rooms – entrances are always at midpoints on each side of the block
    // (verified in parsing). Find all exits from every entrance

    for block in workshop.mundane_blocks() {
        for start in block.edge_midpoints() {
            let exits = mundane_search(block, start);
            if !exits.is_empty() {
                cache.insert(CacheKey::new(block.room_id, start, LEVELS - 1), exits);
            }
        }
    }

    // At each recursive level, for each room, we calculate all paths through that room using the
    // paths through the next lower level. We only calculate paths from entry points with exits

    for level in (0..LEVELS - 1).rev() {
        for block in workshop.recursive_blocks(level) {
            for slot in block.edge_slots() {
                // Note at level 8 we build a level-9 RecursiveBlock (just for geometry, not to
                // read tiles out of)
                let child = block.child_at(slot);
                let entries: Vec<_> = cache
                    .keys()
                    .filter(|key|
                        // Look for child block paths which enter on the same side as we're
                        // entering this block from
                        key.level == child.level
                            && key.room_id == child.room_id
                            && block.directions_for_slot(slot).contains(Directions::from(
                                child.direction_for_coord(key.relative_entry))))
                    .map(|key| slot * block.child_block_width() + key.relative_entry)
                    .collect();
                for entry in entries {
                    let exits = recursive_search(block, entry, &cache);
                    if !exits.is_empty() {
                        cache.insert(CacheKey::new(block.room_id, entry, level), exits);
                    }
                }
            }
        }
    }

    // Find the lowest-cost path at level 0 in room T

    cache
        .iter()
        .filter(|(k, _)| k.level == 0)
        .flat_map(|(_, v)| v)
        // Only take paths that reached the right edge (as opposed to top or bottom)
        .filter(|(coord, _)| coord.x == starting_block.width() - 1)
        .map(|&(_, cost)| cost)
        .min()
        .unwrap()
}

/// Exhaustively search a mundane block starting at `start` (which should be on an edge)
/// Returns a list of visited exits (on edges) as (Coord, path length) tuples
fn mundane_search(block: MundaneBlock, start: Coord) -> Exits {
    let mut queue = VecDeque::from_iter([start]);
    let mut visited: FxHashMap<Coord, usize> = FxHashMap::from_iter([(start, 0)]);

    while let Some(coord) = queue.pop_front() {
        let distance = visited[&coord];
        for adj in coord
            .adjacent_coords()
            .into_iter()
            .filter(|&adj| block.has_path_at(adj))
        {
            visited.entry(adj).or_insert_with(|| {
                queue.push_back(adj);
                distance + 1
            });
        }
    }

    visited
        .into_iter()
        .filter(|&(coord, _)| coord != start && block.is_edge(coord))
        .collect()
}

/// Exhaustively search a recursive block starting at `start` (which should be on an edge)
/// Returns a list of visited exits (on edges) as (Coord, path length) tuples
fn recursive_search(block: RecursiveBlock, start: Coord, cache: &Cache) -> Exits {
    let mut queue = VecDeque::from_iter([start]);
    let mut visited: FxHashMap<Coord, usize> = FxHashMap::from_iter([(start, 0)]);

    while let Some(coord) = queue.pop_front() {
        let cost = visited[&coord];

        let child = block.child_at_coord(coord);
        let key = CacheKey::new(child.room_id, block.coord_in_child(coord), child.level);
        // We don't store keys without valid pathways to avoid blowing up the size of the cache
        if let Some(exits) = cache.get(&key) {
            for &(relative_exit, mut path_cost) in exits {
                let mut exit_address = coord + (relative_exit - key.relative_entry);
                let is_edge = block.is_edge(exit_address);
                if !is_edge {
                    // We're in the middle of this room - go to the start of the next tile
                    exit_address = exit_address.step(child.direction_for_coord(relative_exit));
                    path_cost += 1;
                }
                let improved = match visited.entry(exit_address) {
                    Entry::Occupied(mut e) => {
                        let best_cost = e.get_mut();
                        let improved = *best_cost > cost + path_cost;
                        if improved {
                            *best_cost = cost + path_cost;
                        }
                        improved
                    }
                    Entry::Vacant(e) => {
                        e.insert(cost + path_cost);
                        true
                    }
                };
                // Do not keep traversing from an edge
                if improved && !is_edge {
                    queue.push_back(exit_address);
                }
            }
        }
    }

    visited
        .into_iter()
        .filter(|&(coord, _)| coord != start && block.is_edge(coord))
        .collect()
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct ParseError;

#[derive(Debug, Copy, Clone)]
struct MundaneBlock<'a> {
    room_id: u8,
    tile_width: i64,
    tiles: &'a [bool],
}

impl MundaneBlock<'_> {
    /// An iterator to yield edge (including corner) coordinates
    fn edges(&self) -> impl Iterator<Item = Coord> {
        edges(self.tile_width)
    }

    fn edge_midpoints(&self) -> impl Iterator<Item = Coord> {
        let edge_midpoint = (self.tile_width - 1) / 2;
        [
            Coord::new(0, edge_midpoint),
            Coord::new(edge_midpoint, 0),
            Coord::new(self.tile_width - 1, edge_midpoint),
            Coord::new(edge_midpoint, self.tile_width - 1),
        ]
        .into_iter()
    }

    fn is_valid(&self, coord: Coord) -> bool {
        coord.x >= 0 && coord.y >= 0 && coord.y < self.tile_width && coord.x < self.tile_width
    }

    fn has_path_at(&self, coord: Coord) -> bool {
        self.is_valid(coord) && self.tiles[coord.to_index(self.tile_width)]
    }

    fn is_edge(&self, coord: Coord) -> bool {
        coord.x == 0
            || coord.y == 0
            || coord.y == self.tile_width - 1
            || coord.x == self.tile_width - 1
    }
}

#[derive(Debug, Copy, Clone)]
struct RecursiveBlock<'a> {
    room_id: u8,
    level: u32,
    slot_width: i64,
    slots: &'a [u8],
    workshop: &'a Workshop,
}

impl<'a> RecursiveBlock<'a> {
    /// An iterator to yield possible entry coordinates (edges in slot-space)
    fn edge_slots(&self) -> impl Iterator<Item = Coord> {
        edges(self.slot_width)
            // On level 0, we only take the left edge as a starting point
            .filter(|c| self.level != 0 || c.x == 0)
    }

    fn child_at(&self, slot: Coord) -> RecursiveBlock<'a> {
        self.workshop
            .recursive_block(self.slots[slot.to_index(self.slot_width)], self.level + 1)
    }

    fn child_at_coord(&self, coord: Coord) -> RecursiveBlock<'a> {
        self.child_at(coord / self.child_block_width())
    }

    fn coord_in_child(&self, coord: Coord) -> Coord {
        coord % self.child_block_width()
    }

    fn child_block_width(&self) -> i64 {
        self.slot_width.pow(LEVELS - (self.level + 1))
    }

    fn width(&self) -> i64 {
        self.slot_width.pow(LEVELS - self.level)
    }

    fn is_edge(&self, coord: Coord) -> bool {
        coord.x == 0 || coord.y == 0 || coord.y == self.width() - 1 || coord.x == self.width() - 1
    }

    fn directions_for_slot(&self, slot: Coord) -> Directions {
        if self.level == 0 && slot.x == 0 {
            // Only allow leftward-facing input paths at level 0
            return Directions::Left;
        }

        // A slot can be on a corner and needs to be handled
        match (slot.x, slot.y) {
            (0, 0) => Directions::Left | Directions::Up,
            (x, 0) if x == self.slot_width - 1 => Directions::Up | Directions::Right,
            (x, y) if x == self.slot_width - 1 && y == self.slot_width - 1 => {
                Directions::Right | Directions::Down
            }
            (0, y) if y == self.slot_width - 1 => Directions::Down | Directions::Left,
            (0, _) => Directions::Left,
            (_, 0) => Directions::Up,
            (x, _) if x == self.slot_width - 1 => Directions::Right,
            (_, y) if y == self.slot_width - 1 => Directions::Down,
            _ => unreachable!("should be a coordinate on an edge"),
        }
    }

    fn direction_for_coord(&self, coord: Coord) -> Direction {
        // A coordinate can never be on a corner (parsing guarantees this)
        match (coord.x, coord.y) {
            (0, _) => Direction::Left,
            (_, 0) => Direction::Up,
            (x, _) if x == self.width() - 1 => Direction::Right,
            (_, y) if y == self.width() - 1 => Direction::Down,
            _ => unreachable!("should be a coordinate on an edge"),
        }
    }
}

#[derive(Debug)]
struct Room {
    width: i64,
    recursive: Vec<u8>,
    mundane: Vec<bool>, // true for path, false for wall
}

impl Room {
    fn new(width: usize) -> Self {
        Self {
            width: width as i64,
            recursive: Vec::with_capacity(width * width),
            mundane: Vec::with_capacity(width * width),
        }
    }
}

impl FromStr for Room {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (recursive, mundane) = s.split_once("\n\n").ok_or(ParseError)?;

        let size = recursive.lines().count();
        if size % 2 != 1 {
            // Room edges should have odd width
            return Err(ParseError);
        }

        let mut room = Room::new(size);
        room.recursive
            .extend(recursive.lines().flat_map(|l| l.bytes()));
        room.mundane.extend(
            mundane
                .lines()
                .flat_map(|l| l.bytes().map(|byte| byte == b'.')),
        );

        Ok(room)
    }
}

#[derive(Debug)]
struct Workshop {
    rooms: FxHashMap<u8, Room>,
    room_width: i64,
}

impl Workshop {
    const STARTING_ROOM: u8 = b'T';

    fn new(room_width: i64, rooms: FxHashMap<u8, Room>) -> Self {
        Workshop { rooms, room_width }
    }

    fn mundane_blocks<'a>(&'a self) -> impl Iterator<Item = MundaneBlock<'a>> {
        self.rooms.keys().map(|&k| self.mundane_block(k))
    }

    fn recursive_blocks<'a>(&'a self, level: u32) -> impl Iterator<Item = RecursiveBlock<'a>> {
        self.rooms
            .keys()
            // On level 0, only the starting room is valid
            .filter(move |&k| level != 0 || *k == Self::STARTING_ROOM)
            .map(move |&k| self.recursive_block(k, level))
    }

    fn mundane_block<'a>(&'a self, room_id: u8) -> MundaneBlock<'a> {
        MundaneBlock {
            room_id,
            tile_width: self.room_width,
            tiles: &self.rooms[&room_id].mundane,
        }
    }

    fn recursive_block<'a>(&'a self, room_id: u8, level: u32) -> RecursiveBlock<'a> {
        assert!(level != 0 || room_id == Self::STARTING_ROOM);
        RecursiveBlock {
            room_id,
            slot_width: self.room_width,
            level,
            slots: &self.rooms[&room_id].recursive,
            workshop: self,
        }
    }

    fn starting_block<'a>(&'a self) -> RecursiveBlock<'a> {
        self.recursive_block(Self::STARTING_ROOM, 0)
    }
}

impl FromStr for Workshop {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rooms: FxHashMap<u8, Room> = s
            .trim()
            .split("Room ")
            .filter(|s| !s.is_empty())
            .map(|s| {
                let (header, room) = s.split_once("\n").ok_or(ParseError)?;
                Ok((
                    *header.as_bytes().get(1).ok_or(ParseError)?,
                    room.trim().parse()?,
                ))
            })
            .collect::<Result<_, _>>()?;

        let workshop = Workshop::new(
            rooms.get(&Workshop::STARTING_ROOM).ok_or(ParseError)?.width,
            rooms,
        );

        for block in workshop.mundane_blocks() {
            let edge_midpoints = block.edge_midpoints().collect::<FxHashSet<_>>();
            for edge in block.edges() {
                // Assumption: If walls only have openings at midpoints, it allows us to write
                // simpler code to handle the direction a path enters / exits in
                if block.has_path_at(edge) && !edge_midpoints.contains(&edge) {
                    return Err(ParseError);
                }
            }
        }

        Ok(workshop)
    }
}

/// An iterator to yield edge (including corner) coordinates
fn edges(width: i64) -> impl Iterator<Item = Coord> {
    // Edges
    (1..width - 1)
        .cartesian_product([0, width - 1])
        .flat_map(|(a, b)| [Coord::new(a, b), Coord::new(b, a)])
        .chain(
            // Corners (separately so as not to duplicate)
            [0, width - 1]
                .into_iter()
                .cartesian_product([0, width - 1])
                .map(|(x, y)| Coord::new(x, y)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

        let workshop = input.parse::<Workshop>().expect("should be workshop");
        assert_eq!(part1(&workshop), 19472200);
    }
}
