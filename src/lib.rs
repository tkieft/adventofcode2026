use bitflags::bitflags;
use std::{
    fmt,
    ops::{Add, Div, Mul, Neg, Rem, RemAssign, Sub},
};

pub fn gcd(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
    ];

    pub fn opposite(&self) -> Direction {
        match *self {
            Direction::Up => Direction::Down,
            Direction::Right => Direction::Left,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
        }
    }
}

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Directions: u8 {
        const Up    = 0b0001;
        const Right = 0b0010;
        const Down  = 0b0100;
        const Left  = 0b1000;
    }
}

impl Directions {
    pub fn directions(self) -> impl Iterator<Item = Direction> {
        Direction::ALL
            .into_iter()
            .filter(move |&d| self.contains(d.into()))
    }
}

impl From<Direction> for Directions {
    fn from(value: Direction) -> Self {
        match value {
            Direction::Up => Directions::Up,
            Direction::Right => Directions::Right,
            Direction::Down => Directions::Down,
            Direction::Left => Directions::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Coord {
    pub x: i64,
    pub y: i64,
}

impl Coord {
    pub fn new(x: i64, y: i64) -> Self {
        Coord { x, y }
    }

    pub fn adjacent_coords(&self) -> Vec<Coord> {
        Direction::ALL.into_iter().map(|d| self.step(d)).collect()
    }

    pub fn adjacent_directions(&self) -> Vec<(Direction, Coord)> {
        Direction::ALL
            .into_iter()
            .map(|d| (d, self.step(d)))
            .collect()
    }

    /// Returns the Manhattan distance
    pub fn distance_to(&self, other: Coord) -> u64 {
        other.x.abs_diff(self.x) + other.y.abs_diff(self.y)
    }

    pub fn step(&self, direction: Direction) -> Coord {
        match direction {
            Direction::Up => Coord::new(self.x, self.y - 1),
            Direction::Right => Coord::new(self.x + 1, self.y),
            Direction::Down => Coord::new(self.x, self.y + 1),
            Direction::Left => Coord::new(self.x - 1, self.y),
        }
    }

    pub fn to_index(&self, stride: i64) -> usize {
        (self.y * stride + self.x) as usize
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Neg for Coord {
    type Output = Coord;
    fn neg(self) -> Self::Output {
        Coord {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl Add for Coord {
    type Output = Coord;
    fn add(self, rhs: Coord) -> Self::Output {
        Coord {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Coord {
    type Output = Coord;
    fn sub(self, rhs: Coord) -> Self::Output {
        Coord {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Mul<i64> for Coord {
    type Output = Coord;
    fn mul(self, rhs: i64) -> Self::Output {
        Coord {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

/// Truncates per-axis
impl Div<i64> for Coord {
    type Output = Coord;
    fn div(self, rhs: i64) -> Self::Output {
        Coord {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Rem<i64> for Coord {
    type Output = Coord;
    fn rem(self, rhs: i64) -> Self::Output {
        Coord {
            x: self.x % rhs,
            y: self.y % rhs,
        }
    }
}

impl RemAssign<i64> for Coord {
    fn rem_assign(&mut self, rhs: i64) {
        self.x = self.x % rhs;
        self.y = self.y % rhs;
    }
}
