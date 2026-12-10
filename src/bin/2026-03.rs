use adventofcode_rust::utils::{
    file::read_to_lines, geometry::Position2d, grid::Grid, string::lines_to_grid,
};

const YEAR: &str = "2026";
const DAY: &str = "03";

fn main() {
    let data = parse_data(format!("data/{YEAR}-{DAY}.txt")).expect("Invalid input data");
    println!("Part 1: {:?}", day01(&data));
    println!("Part 2: {:?}", day02(&data));
}

fn parse_data(filename: String) -> Result<Grid<char>, std::io::Error> {
    let mut grid = lines_to_grid(read_to_lines(filename)?);
    grid.retain('#');

    Ok(grid)
}

struct SquareFinder {
    grid: Grid<char>,
}

impl SquareFinder {
    pub fn new(grid: Grid<char>) -> Self {
        Self { grid }
    }

    pub fn find(&self, rotate: bool) -> u32 {
        let mut found = 0;
        let lr = self.grid.lower_right();
        for x in 0..=(lr.x - 1) {
            // One short of end of the row
            for y in 0..lr.y {
                if let Some(_c) = self.grid.get(Position2d::new(x, y)) {
                    let x_range = x + 1..=lr.x;
                    let y_range = if rotate {
                        y.clone()..=lr.y.clone()
                    } else {
                        y.clone()..=y.clone()
                    };

                    // Look for a second corner to the right and down (+x, +y)
                    for xx in x_range {
                        for yy in y_range.clone() {
                            let (dx, dy) = (xx - x, yy - y);

                            let c1 = Position2d::new(x, y);
                            let c2 = &c1 + (dx, dy);
                            let c3 = &c2 + (-dy, dx);
                            let c4 = &c3 + (-dx, -dy);

                            let corners = vec![c1, c2, c3, c4];
                            if self.grid.contains_keys(&corners) {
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
    finder.find(false)
}

fn day02(grid: &Grid<char>) -> u32 {
    let finder = SquareFinder::new(grid.clone());
    finder.find(true)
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
            let mut grid = lines_to_grid(l);
            grid.retain('#');
            let finder = SquareFinder::new(grid);

            let result = finder.find(false);
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn part2() {
        for (lines, expected) in vec![
            (vec![".#...", "....#", ".....", "#....", "...#."], 1),
            (
                vec![
                    "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
                ],
                6,
            ),
            (
                vec![
                    "#######", "#######", "#######", "#######", "#######", "#######", "#######",
                ],
                196,
            ),
        ] {
            let l = lines.into_iter().map(String::from).collect();
            let mut grid = lines_to_grid(l);
            grid.retain('#');
            let finder = SquareFinder::new(grid);

            let result = finder.find(true);
            assert_eq!(result, expected);
        }
    }
}
