use std::{
    fs::File,
    io::{BufReader, Read},
};

const YEAR: &str = "2026";
const DAY: &str = "02";

fn main() {
    let data = parse_data(format!("data/{YEAR}-{DAY}.txt")).expect("Invalid input data");
    println!("Day 1: {:?}", day01(&data));
    println!("Day 2: {:?}", day02(&data));
}

struct WaypointTracker {
    pub position: u32,
    index: usize,
    colors: Vec<char>,
}

impl WaypointTracker {
    pub fn new(colors: Vec<char>) -> Self {
        Self {
            position: 0,
            index: 0,
            colors,
        }
    }

    fn advance(&mut self) {
        self.index += 1;
        if self.index == self.colors.len() {
            self.index = 0;
        }
        self.position += 1;
    }

    fn current(&self) -> &char {
        &self.colors[self.index]
    }

    fn move_to(&mut self, color: &char) {
        for _ in 0..self.colors.len() {
            self.advance();
            if self.current() == color {
                return;
            }
        }
        panic!("Invalid color [{color}]");
    }

    pub fn follow(&mut self, path: &str) {
        for waypoint in path.chars() {
            self.move_to(&waypoint);
        }
    }
}

fn parse_data(filename: String) -> Result<String, std::io::Error> {
    let file = File::open(filename)?;
    let mut reader = BufReader::new(file);
    let mut data = "".to_string();
    let _ = reader.read_to_string(&mut data);
    data = data.replace(['\n', '\r'], "");

    dbg!(&data);
    Ok(data)
}

fn day01(data: &String) -> u32 {
    let mut tracker = WaypointTracker::new("roygbv".chars().collect());
    tracker.follow(data);
    tracker.position
}

fn day02(data: &String) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn part1() {
        for (path, expected) in vec![
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            let mut tracker = WaypointTracker::new("roygbv".chars().collect());
            tracker.follow(path);
            assert_eq!(tracker.position, expected);
        }
    }

    #[test]
    fn part2() {
        // let filename = format!("data/{YEAR}-{DAY}-example.txt");
        // let data = parse_data(filename).unwrap();
        // assert_eq!(day02(&data), 193050);
    }
}
