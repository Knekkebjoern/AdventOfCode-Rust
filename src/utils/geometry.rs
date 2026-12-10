use std::ops::Add;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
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
