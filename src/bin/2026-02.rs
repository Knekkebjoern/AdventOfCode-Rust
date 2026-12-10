use adventofcode_rust::utils;

const YEAR: &str = "2026";
const DAY: &str = "02";

fn main() {
    let data = parse_data(format!("data/{YEAR}-{DAY}.txt")).expect("Invalid input data");
    println!("Part 1: {:?}", day01(&data));
    println!("Part 2: {:?}", day02(&data));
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

    pub fn follow_longest(&mut self, path: &str) {
        let f = |a| match a {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid color"),
        };

        let mut chars: Vec<_> = path.chars().into_iter().collect();
        chars.sort_by(|a, b| f(*a).cmp(&f(*b)));
        chars.reverse();
        let sorted_path = chars.into_iter().collect::<String>();
        self.follow(&sorted_path);
    }
}

fn parse_data(filename: String) -> Result<String, std::io::Error> {
    utils::file::read_to_string(filename)
}

fn day01(data: &String) -> u32 {
    let mut tracker = WaypointTracker::new("roygbv".chars().collect());
    tracker.follow(data);
    tracker.position
}

fn day02(data: &String) -> u32 {
    let mut tracker = WaypointTracker::new("roygbv".chars().collect());
    tracker.follow_longest(data);
    tracker.position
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
        for (path, expected) in vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            let mut tracker = WaypointTracker::new("roygbv".chars().collect());

            tracker.follow_longest(path);
            assert_eq!(tracker.position, expected, "Path: {path}");
        }
    }
}
