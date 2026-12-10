use adventofcode_rust::utils::{
    file::read_to_lines, geometry::Position, grid::Grid, string::lines_to_grid,
};

const YEAR: &str = "2026";
const DAY: &str = "03";

fn main() {
    let data = parse_data(format!("data/{YEAR}-{DAY}.txt")).expect("Invalid input data");
    println!("Part 1: {:?}", day01(&data));
    println!("Part 2: {:?}", day02(&data));
}

fn parse_data(filename: String) -> Result<Grid<char>, std::io::Error> {
    Ok(lines_to_grid(read_to_lines(filename)?))
}

struct Square {
    upper_left: Position,
    side: usize,
}

struct SquareFinder {
    grid: Grid<char>,
    found: u32,
}

impl SquareFinder {
    pub fn new(grid: Grid<char>) -> Self {
        Self { grid, found: 0 }
    }

    pub fn find(&self) -> u32 {
        let mut found = 0;
        let lr = self.grid.lower_right();
        for x in 0..=(lr.x - 1) {
            // One short of end of the row
            for y in 0..lr.y {
                if let Some(c) = self.grid.get(Position::new(x, y))
                    && *c == '#'
                {
                    //dbg!((x, y), self.grid.get(Position::new(x, y)));
                    for xx in x + 1..=lr.x {
                        //dbg!((xx, y), self.grid.get(Position::new(xx, y)));
                        if let Some(cc) = self.grid.get(Position::new(xx, y))
                            && *cc == '#'
                        {
                            // x and xx are both '#' on the same row
                            // Look for the other corners
                            let side = xx - x;
                            let pos3 = Position::new(xx, y + side);
                            let pos4 = Position::new(x, y + side);

                            if let Some(c3) = self.grid.get(pos3)
                                && *c3 == '#'
                                && let Some(c4) = self.grid.get(pos4)
                                && *c4 == '#'
                            {
                                found += 1;
                            }
                        }
                    }
                }
            }
        }

        found
    }
}

fn day01(grid: &Grid<char>) -> u32 {
    let finder = SquareFinder::new(grid.clone());
    finder.find()
}

fn day02(data: &Grid<char>) -> u32 {
    // let mut tracker = WaypointTracker::new("roygbv".chars().collect());
    // tracker.follow_longest(data);
    // tracker.position
    0
}

#[cfg(test)]
mod tests {
    use adventofcode_rust::utils::string::lines_to_grid;

    use crate::SquareFinder;

    #[test]
    fn part1() {
        for (lines, expected) in vec![
            (vec!["#...#", ".....", ".....", ".....", "#...#"], 1),
            (vec!["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 1),
            (
                vec![
                    "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#",
                ],
                2,
            ),
            (vec!["#####", "#####", "#####", "#####", "#####"], 30),
        ] {
            let l = lines.into_iter().map(String::from).collect();
            let grid = lines_to_grid(l);
            let finder = SquareFinder::new(grid);

            let result = finder.find();
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn part2() {}
}
