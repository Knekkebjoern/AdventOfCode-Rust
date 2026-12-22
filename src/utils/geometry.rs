use std::ops::Sub;
use std::{collections::HashSet, fmt::Display, ops::Add};

#[derive(Debug, Clone)]
pub enum OrthogonalDirection {
    North,
    South,
    East,
    West,
}

#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq)]
pub struct Position2d {
    pub x: i32,
    pub y: i32,
}

impl Position2d {
    pub fn new(x: i32, y: i32) -> Self {
        Position2d { x, y }
    }
}

impl Add<(i32, i32)> for &Position2d {
    type Output = Position2d;

    fn add(self, rhs: (i32, i32)) -> Self::Output {
        Position2d::new(self.x + rhs.0, self.y + rhs.1)
    }
}

impl Sub<Position2d> for Position2d {
    type Output = Position2d;

    fn sub(self, rhs: Position2d) -> Self::Output {
        Position2d::new(self.x - rhs.x, self.y - rhs.y)
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Vector2d {
    pub x: i32,
    pub y: i32,
}

impl Vector2d {
    pub fn new(x: i32, y: i32) -> Self {
        Vector2d { x, y }
    }
}

#[derive(Debug, Clone, Hash, PartialEq)]
pub struct Edge {
    pub a: u32,
    pub b: u32,
}

impl Edge {
    pub fn new(a: u32, b: u32) -> Self {
        Self { a, b }
    }
}

#[derive(Debug, Clone, Eq)]
pub struct Vertex {
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

impl Vertex {
    pub fn new(a: u32, b: u32, c: u32) -> Self {
        Self { a, b, c }
    }

    pub fn from_edges(edge1: &Edge, edge2: &Edge) -> Option<Self> {
        if edge1 == edge2 {
            return None;
        }

        if edge1.a == edge2.a {
            Some(Self::new(edge1.b, edge1.a, edge2.b))
        } else if edge1.b == edge2.a {
            Some(Self::new(edge1.a, edge1.b, edge2.b))
        } else if edge1.a == edge2.b {
            Some(Self::new(edge1.b, edge1.a, edge2.a))
        } else if edge1.b == edge2.b {
            Some(Self::new(edge1.a, edge1.b, edge2.a))
        } else {
            None
        }
    }
}

impl PartialEq for Vertex {
    fn eq(&self, other: &Self) -> bool {
        (self.a == other.a && self.b == other.b && self.c == other.c)
            || (self.a == other.c && self.b == other.b && self.c == other.a)
    }
}

use std::hash::Hash;
impl Hash for Vertex {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let mut v = vec![self.a, self.b, self.c];
        v.sort();
        for x in v {
            x.hash(state);
        }
    }
}

impl Display for Vertex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Vertex [a: {}, b: {}, c: {}]", self.a, self.b, self.c)
    }
}

#[derive(Debug, Clone, Eq)]
pub struct Square {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

impl Square {
    pub fn new(a: u32, b: u32, c: u32, d: u32) -> Self {
        Self { a, b, c, d }
    }

    pub fn from_vertices(v1: &Vertex, v2: &Vertex) -> Option<Self> {
        if v1 == v2 {
            return None;
        }

        match (v1.a == v2.a && v1.c == v2.c, v1.a == v2.c && v1.c == v2.a) {
            (true, false) => Some(Self::new(v1.a, v1.b, v1.c, v2.b)),
            (false, true) => Some(Self::new(v1.a, v1.b, v1.c, v2.b)),
            _ => None,
        }
    }

    pub fn from_reversed(other: &Self) -> Self {
        Self {
            a: other.d,
            b: other.c,
            c: other.b,
            d: other.a,
        }
    }

    pub fn vertices(&self) -> Vec<Vertex> {
        vec![
            Vertex::new(self.a, self.b, self.c),
            Vertex::new(self.b, self.c, self.d),
            Vertex::new(self.c, self.d, self.a),
            Vertex::new(self.d, self.a, self.b),
        ]
    }

    pub fn get_faces(&self) -> [(u32, u32, OrthogonalDirection); 4] {
        [
            (self.a, self.b, OrthogonalDirection::North),
            (self.b, self.c, OrthogonalDirection::East),
            (self.c, self.d, OrthogonalDirection::South),
            (self.d, self.a, OrthogonalDirection::West),
        ]
    }

    pub fn get_matching_faces(
        &self,
        other: &Self,
    ) -> Option<(OrthogonalDirection, OrthogonalDirection)> {
        for (a1, b1, dir1) in self.get_faces() {
            for (a2, b2, dir2) in other.get_faces() {
                // A matching face is running in the opposite direction
                // A->B  B->X
                // ^  |  ^  |
                // |  v  |  v
                // D<-C  C<-Y
                if a1 == b2 && a2 == b1 {
                    return Some((dir1, dir2));
                }
            }
        }
        None
    }

    // Rotate clockwise
    pub fn rotate(&mut self, steps: u32) {
        let steps = steps % 4;
        for _ in 0..steps {
            let tmp = self.a;
            self.a = self.d;
            self.d = self.c;
            self.c = self.b;
            self.b = tmp;
        }
    }
}

impl PartialEq for Square {
    fn eq(&self, other: &Self) -> bool {
        let a = HashSet::<u32>::from_iter(vec![self.a, self.b, self.c, self.d]);
        let b = HashSet::<u32>::from_iter(vec![other.a, other.b, other.c, other.d]);
        a == b
    }
}

impl Hash for Square {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let mut v = vec![self.a, self.b, self.c, self.d];
        v.sort();
        Hash::hash_slice(&v, state);
    }
}
