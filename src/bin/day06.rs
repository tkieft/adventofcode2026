use std::collections::HashMap;

use adventofcode2026::Coord;
use regex::Regex;

fn main() {
    let input = include_str!("../../input/day06.txt");
    let grid = create_grid(input);
    println!("Part 1: {}", part1(&grid));
    println!(
        "Part 2: {}",
        part2(
            &grid,
            2026,
            &[
                (1, Coord::new(47, 30)),
                (2, Coord::new(29, 59)),
                (3, Coord::new(56, 35))
            ]
        )
    );
}

fn part1(grid: &Grid) -> u64 {
    let mid = grid.size / 2;
    grid.node_at(Coord::new(mid, mid)).unwrap()
}

fn part2(grid: &Grid, probe: u64, anchors: &[(u64, Coord)]) -> Coord {
    assert!(!anchors.is_empty(), "anchors cannot be empty");

    let mut grid = grid.clone();
    for i in 0..8 {
        let deltas = anchors
            .iter()
            .map(|&(n, coord)| {
                coord
                    - grid
                        .position_of(n)
                        .unwrap_or_else(|| panic!("node {n} not found"))
            })
            .collect::<Vec<_>>();

        // If this is just a simple translation, we've found our orientation - return the
        // translated point
        if deltas.iter().all(|d| *d == deltas[0]) {
            return grid.position_of(probe).expect("probe not found") + deltas[0];
        }

        grid = grid.rotated();
        // Flip once we're back at the start rotation
        if i == 3 {
            grid = grid.flipped();
        }
    }
    panic!("No orientation matches the anchors")
}

#[derive(Default, Clone)]
struct Grid {
    size: i64,
    node_positions: HashMap<u64, Coord>,
    position_nodes: HashMap<Coord, u64>,
}

impl Grid {
    fn new(size: i64) -> Self {
        Grid {
            size,
            ..Default::default()
        }
    }

    fn insert(&mut self, node: u64, position: Coord) {
        self.node_positions.insert(node, position);
        self.position_nodes.insert(position, node);
    }

    fn position_of(&self, node: u64) -> Option<Coord> {
        self.node_positions.get(&node).copied()
    }

    fn node_at(&self, position: Coord) -> Option<u64> {
        self.position_nodes.get(&position).copied()
    }

    fn has_node(&self, node: u64) -> bool {
        self.node_positions.contains_key(&node)
    }

    fn has_position(&self, position: Coord) -> bool {
        self.position_nodes.contains_key(&position)
    }

    fn in_bounds(&self, coord: Coord) -> bool {
        coord.x >= 0 && coord.x < self.size && coord.y >= 0 && coord.y < self.size
    }

    fn is_corner(&self, coord: Coord) -> bool {
        [coord.x, coord.y]
            .into_iter()
            .all(|x| x == 0 || x == self.size - 1)
    }

    fn is_wall(&self, coord: Coord) -> bool {
        [coord.x, coord.y]
            .into_iter()
            .any(|x| x == 0 || x == self.size - 1)
    }

    /// Returns a new grid representing the input rotated 90º counterclockwise (y increasing
    /// downward)
    fn rotated(&self) -> Grid {
        let mut grid = Grid::new(self.size);
        for (&node, &position) in self.node_positions.iter() {
            grid.insert(node, Coord::new(position.y, (self.size - 1) - position.x));
        }
        grid
    }

    /// Returns a new grid representing the input horizontally flipped
    fn flipped(&self) -> Grid {
        let mut grid = Grid::new(self.size);
        for (&node, &position) in self.node_positions.iter() {
            grid.insert(node, Coord::new((self.size - 1) - position.x, position.y));
        }
        grid
    }
}

fn create_grid(input: &str) -> Grid {
    let re_line = Regex::new(r"^(\d+)-((\d+,?)*)$").unwrap();

    let mut node_neighbors: HashMap<u64, Vec<u64>> = HashMap::new();

    for line in input.lines() {
        let caps = re_line
            .captures(line)
            .unwrap_or_else(|| panic!("Invalid line {line}"));
        let node = caps[1].parse::<u64>().unwrap();
        for c in caps[2].split(",").map(|s| s.parse().unwrap()) {
            node_neighbors.entry(node).or_default().push(c);
            node_neighbors.entry(c).or_default().push(node);
        }
    }

    // Place the nodes in the grid
    let mut grid = Grid::new(node_neighbors.len().isqrt() as i64);
    assert_eq!(
        grid.size.pow(2),
        node_neighbors.len() as i64,
        "Nodes do not form a square"
    );

    // Queue of nodes to operate on
    let mut to_visit: Vec<u64> = Vec::new();

    // We take any corner to start: it doesn't matter if the grid is rotated
    let corner = *node_neighbors
        .iter()
        .find(|(_, neighbors)| neighbors.len() == 2)
        .unwrap()
        .0;
    grid.insert(corner, Coord::new(0, 0));
    to_visit.push(corner);

    // Fill in the grid
    // We can be greedy: put any node at the first spot it satisfies all conditions
    // The grid has no defined orientation until part 2
    while let Some(node) = to_visit.pop() {
        let position = grid
            .position_of(node)
            .expect("node being visited should be placed");
        let unplaced_neighbors = node_neighbors[&node]
            .iter()
            .copied()
            .filter(|&n| !grid.has_node(n))
            .collect::<Vec<_>>();

        for to_place in unplaced_neighbors {
            let Some(found_position) = position.adjacent_coords().into_iter().find(|&candidate| {
                // Valid coordinate on our grid
                grid.in_bounds(candidate) &&

                // This position is unoccupied
                !grid.has_position(candidate) &&

                // All placed neighbors of the node being placed are exactly 1 away
                node_neighbors[&to_place].iter().all(|&n|
                    grid.position_of(n).is_none_or(|p| p.distance_to(candidate) == 1)
                ) &&

                // All of candidate's adjacent coordinates are empty or contain neighbors of the
                // node being placed
                candidate.adjacent_coords().into_iter().all(|p| {
                    grid.node_at(p).is_none_or(|n| node_neighbors[&to_place].contains(&n))
                }) &&

                // Ensure that the node goes on an appropriate square type
                match node_neighbors[&to_place].len() {
                    2 => grid.is_corner(candidate),
                    3 => grid.is_wall(candidate) && !grid.is_corner(candidate),
                    4 => !grid.is_wall(candidate),
                    _ => panic!("Invalid number of neighbors"),
                }
            }) else {
                panic!("Couldn't place node!")
            };

            grid.insert(to_place, found_position);
            to_visit.push(to_place);
        }
    }

    grid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let input = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
        let grid = create_grid(input);
        assert_eq!(part1(&grid), 6);
        assert_eq!(
            part2(
                &grid,
                7,
                &[
                    (1, Coord::new(11, 20)),
                    (2, Coord::new(10, 22)),
                    (3, Coord::new(12, 20))
                ]
            ),
            Coord::new(12, 22)
        );
    }
}
