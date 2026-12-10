use std::collections::HashMap;

use super::geometry::Position2d;

#[derive(Debug, Clone)]
// Upper left is (0,0). Y grows down.
pub struct Grid<T> {
    data: HashMap<Position2d, T>,

    min_x: i32,
    max_x: i32,
    min_y: i32,
    max_y: i32,
}

impl<T: PartialEq + std::fmt::Debug> Grid<T> {
    pub fn new() -> Self {
        Self {
            data: HashMap::<Position2d, T>::new(),
            min_x: 0,
            max_x: 0,
            min_y: 0,
            max_y: 0,
        }
    }

    pub fn get(&self, position: Position2d) -> Option<&T> {
        self.data.get(&position)
    }

    pub fn insert(&mut self, position: Position2d, value: T) {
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

    pub fn upper_left(&self) -> Position2d {
        Position2d::new(self.min_x, self.min_y)
    }

    pub fn lower_right(&self) -> Position2d {
        Position2d::new(self.max_x, self.max_y)
    }

    pub fn retain(&mut self, value: T) {
        self.data.retain(|_, v| *v == value);
    }

    pub fn keys(&self) -> Vec<Position2d> {
        self.data.keys().map(|k| k.clone()).collect()
    }

    pub fn contains_keys(&self, keys: &Vec<Position2d>) -> bool {
        for k in keys.iter() {
            if !self.data.contains_key(k) {
                return false;
            }
        }
        true
    }

    pub fn print(&self) {
        let ul = self.upper_left();
        let lr = self.lower_right();

        for x in ul.x..=lr.x {
            for y in ul.y..=lr.y {
                if let Some(_c) = self.data.get(&Position2d::new(x, y)) {
                    print!("#",);
                } else {
                    print!(".");
                }
            }
            println!("");
        }
    }
}
