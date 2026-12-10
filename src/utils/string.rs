use super::{geometry::Position2d, grid::Grid};

pub fn lines_to_grid(lines: Vec<String>) -> Grid<char> {
    let mut grid = Grid::<char>::new();

    for (x, s) in lines.iter().enumerate() {
        for (y, c) in s.chars().enumerate() {
            grid.insert(Position2d::new(x as i32, y as i32), c);
        }
    }
    grid
}
