use std::collections::HashMap;

use super::geometry::Position;

#[derive(Debug, Clone)]
// Upper left is (0,0). Y grows down.
pub struct Grid<T> {
    data: HashMap<Position, T>,

    min_x: i32,
    max_x: i32,
    min_y: i32,
    max_y: i32,
}

impl<T> Grid<T> {
    pub fn new() -> Self {
        Self {
            data: HashMap::<Position, T>::new(),
            min_x: 0,
            max_x: 0,
            min_y: 0,
            max_y: 0,
        }
    }

    pub fn get(&self, position: Position) -> Option<&T> {
        self.data.get(&position)
    }

    pub fn insert(&mut self, position: Position, value: T) {
        self.data.insert(position.clone(), value);
        if position.x < self.min_x {
            self.min_x = position.x
        }
        if position.x > self.max_x {
            self.max_x = position.x
        }
        if position.y < self.min_y {
            self.min_y = position.y
        }
        if position.y > self.max_y {
            self.max_y = position.y
        }
    }

    pub fn upper_left(&self) -> Position {
        Position::new(self.min_x, self.min_y)
    }

    pub fn lower_right(&self) -> Position {
        Position::new(self.max_x, self.max_y)
    }
}
