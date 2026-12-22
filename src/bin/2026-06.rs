use std::collections::{HashMap, HashSet};

use adventofcode_rust::utils::geometry::{
    Edge,
    OrthogonalDirection::{self, *},
    Square,
};
use adventofcode_rust::utils::{file::read_to_lines, geometry::Vertex};
use nom::{
    IResult, Parser, bytes::complete::tag, character::complete::digit1, combinator::map_res,
    multi::separated_list1,
};
use tests::squares_to_grid;

const YEAR: &str = "2026";
const DAY: &str = "06";

fn main() {
    let filename = format!("data/{YEAR}-{DAY}.txt");

    let mut edges = vec![];
    for line in read_to_lines(filename).unwrap() {
        edges.append(&mut parse_line(&line).expect("Invalid input"));
    }

    println!("Part 1: {:?}", part1(&edges));
    println!("Part 2: {:?}", part2(&edges));
}

fn parse_int(input: &str) -> IResult<&str, u32> {
    map_res(digit1, str::parse).parse(input)
}

fn parse_line(line: &str) -> Result<Vec<Edge>, std::io::Error> {
    let mut edges = vec![];

    let (rest, (a, _)) = (parse_int, tag("-")).parse(line).expect("Invalid input");
    let (_rest, bs) = separated_list1(tag(","), parse_int)
        .parse(rest)
        .expect("Invalid input");

    for b in bs {
        edges.push(Edge::new(a, b));
    }

    Ok(edges)
}

fn part1(edges: &Vec<Edge>) -> u32 {
    let mut graph = Graph::new(edges.clone());
    while graph.shrink() != 0 {
        // dbg!(&graph);
        // println!("Graph count: {:?}", graph.edges.len());
    }

    let m = graph.max_connections();
    assert_eq!(m.len(), 1);
    m[0]
}

fn part2(edges: &Vec<Edge>) -> u32 {
    let vertices_set = edges_to_vertices(&edges);
    let squares_set = vertices_to_squares(&vertices_set);

    let squares_info = match_squares(squares_set);

    let grid = squares_to_grid(&squares_info);

    0
}

#[derive(Debug)]
struct Graph {
    edges: Vec<Edge>,
}

impl Graph {
    pub fn new(edges: Vec<Edge>) -> Self {
        Self { edges }
    }

    // Removes nodes with fewest edges.
    // Returns the number of NODES removed.
    pub fn shrink(&mut self) -> u32 {
        // Assumes a single node in the center with 4 edges
        if self.edges.len() <= 4 {
            return 0;
        }

        let mut connections = HashMap::<u32, u32>::new();

        for edge in &self.edges {
            for id in [edge.a, edge.b] {
                connections
                    .entry(id)
                    .and_modify(|counter| *counter += 1)
                    .or_insert(1);
            }
        }

        let mut min_connections = u32::MAX;
        let mut to_trim = HashSet::<u32>::new();

        for (id, count) in connections {
            if count < min_connections {
                to_trim.clear();
                min_connections = count;
            }

            if count == min_connections {
                to_trim.insert(id);
            }
        }

        if to_trim.is_empty() {
            return 0;
        }

        let mut new_edges = vec![];

        for i in 0..self.edges.len() {
            let edge = &self.edges[i];
            if to_trim.contains(&edge.a) || to_trim.contains(&edge.b) {
                //println!("Removing : {:?}", edge);
            } else {
                new_edges.push(edge.clone());
            }
        }
        self.edges = new_edges;

        to_trim.len() as u32
    }

    // Returns the NODEs with the most connections
    pub fn max_connections(&self) -> Vec<u32> {
        let mut connections = HashMap::<u32, u32>::new();

        for edge in &self.edges {
            for id in [edge.a, edge.b] {
                connections
                    .entry(id)
                    .and_modify(|counter| *counter += 1)
                    .or_insert(1);
            }
        }

        let mut max_connections = u32::MIN;
        let mut res = HashSet::<u32>::new();

        for (id, count) in connections {
            if count > max_connections {
                res.clear();
                max_connections = count;
            }

            if count == max_connections {
                res.insert(id);
            }
        }

        res.into_iter().collect()
    }
}

pub fn edges_to_vertices(edges: &[Edge]) -> HashSet<Vertex> {
    let mut vertices_set = HashSet::<Vertex>::new();
    for (i, e1) in edges.iter().enumerate() {
        for e2 in &edges[i..edges.len()] {
            if let Some(vertex) = Vertex::from_edges(e1, e2) {
                //println!("{:?} {:?} -> {:?}", e1, e2, &vertex);
                vertices_set.insert(vertex);
            }
        }
    }
    vertices_set
}

pub fn vertices_to_squares(vertices_set: &HashSet<Vertex>) -> HashSet<Square> {
    let vertices: Vec<Vertex> = vertices_set.clone().into_iter().collect();
    let mut squares_set = HashSet::<Square>::new();
    for i in 0..vertices.len() - 1 {
        for j in i + 1..vertices.len() {
            let v1 = &vertices[i];
            let v2 = &vertices[j];
            if let Some(square) = Square::from_vertices(&v1, &v2) {
                let mut valid = true;
                for v in &square.vertices() {
                    if !vertices_set.contains(&v) {
                        valid = false;
                    }
                }
                if valid {
                    squares_set.insert(square);
                }
            }
        }
    }
    squares_set
}

pub fn match_rotated(square1: &Square, square2: &Square) -> Option<(OrthogonalDirection, Square)> {
    let matched_info = if let Some((face1, face2)) = square1.get_matching_faces(&square2) {
        Some((face1, face2, square2.clone()))
    } else {
        let reversed_square = Square::from_reversed(&square2);

        if let Some((face1, face2)) = square1.get_matching_faces(&reversed_square) {
            Some((face1, face2, reversed_square.clone()))
        } else {
            None
        }
    };

    if let Some((face1, face2, mut square2)) = matched_info {
        // println!("sqare1: {:?}", square1);
        // println!("sqare2: {:?}", square2);
        // println!("face1: {:?} face2: {:?}", face1, face2);
        match (&face1, &face2) {
            (North, South) => {}
            (South, North) => {}
            (East, West) => {}
            (West, East) => {}
            (North, North) => {
                square2.rotate(2);
            }
            (North, East) => square2.rotate(1),
            (North, West) => square2.rotate(3),
            (South, South) => square2.rotate(2),
            (South, East) => square2.rotate(3),
            (South, West) => square2.rotate(1),
            (East, North) => square2.rotate(3),
            (East, South) => square2.rotate(1),
            (East, East) => square2.rotate(2),
            (West, North) => square2.rotate(1),
            (West, South) => square2.rotate(3),
            (West, West) => square2.rotate(2),
        };
        //dbg!((&face1, &face2));
        //dbg!(&square1, &square2);
        Some((face1, square2))
    } else {
        None
    }
}

pub fn match_squares(squares_set: HashSet<Square>) -> Vec<((i32, i32), Square)> {
    let mut unmatched: Vec<Square> = squares_set.clone().into_iter().collect();
    // Our starting square
    let mut matched = vec![((0, 0), unmatched.pop().unwrap())];

    while !unmatched.is_empty() {
        for i in 0..matched.len() {
            let ((x, y), square1) = matched[i].clone();
            // Traverse backwards so that we can delete along the way
            for j in (0..unmatched.len()).rev() {
                // square2 matches face1 of square1
                if let Some((face1, square2)) = match_rotated(&square1, &unmatched[j]) {
                    unmatched.remove(j);
                    let pos = match &face1 {
                        North => (x, y + 1),
                        South => (x, y - 1),
                        East => (x + 1, y),
                        West => (x - 1, y),
                    };
                    matched.push((pos, square2));
                }
            }
        }
    }
    matched
}

#[cfg(test)]
mod tests {

    use std::hash::{DefaultHasher, Hash, Hasher};

    use adventofcode_rust::utils::geometry::{Position2d, Square, Vertex};

    use crate::*;

    #[test]
    fn parsing() {
        let edges = parse_line("7-8").expect("ERROR");
        assert_eq!(1, edges.len());
        assert_eq!(Edge::new(7, 8), edges[0]);

        let edges = parse_line("7-8,1").expect("ERROR");
        assert_eq!(2, edges.len());
        assert_eq!(Edge::new(7, 8), edges[0]);
        assert_eq!(Edge::new(7, 1), edges[1]);

        let edges = parse_line("7-8,1,3").expect("ERROR");
        assert_eq!(3, edges.len());
        assert_eq!(Edge::new(7, 8), edges[0]);
        assert_eq!(Edge::new(7, 1), edges[1]);
        assert_eq!(Edge::new(7, 3), edges[2]);
    }

    #[test]
    fn part1() {
        let test_edges = vec!["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];
        let mut edges = vec![];
        for line in test_edges {
            edges.append(&mut parse_line(&line).expect("Invalid input"));
        }

        assert_eq!(edges.len(), 12);

        let mut graph = Graph::new(edges);
        graph.shrink();

        //  9
        //  |
        //1-6-5
        //  |
        //  8
        assert_eq!(graph.edges.len(), 4);
        let m = graph.max_connections();
        assert_eq!(m.len(), 1);
        assert_eq!(m[0], 6);
    }

    #[test]
    fn hashing() {
        let square = Square::new(4, 1, 6, 9);
        let v1 = Vertex::new(4, 1, 6);
        let v2 = Vertex::new(6, 9, 4);
        let v3 = Vertex::new(9, 6, 1);
        let v4 = Vertex::new(1, 4, 9);
        let mut vertices_set = HashSet::<Vertex>::new();
        vertices_set.insert(v1.clone());
        vertices_set.insert(v2.clone());
        vertices_set.insert(v3.clone());
        vertices_set.insert(v4.clone());
        assert_eq!(Square::from_vertices(&v1, &v2), Some(square.clone()));
        for v in square.vertices() {
            assert_eq!(
                vertices_set.contains(&v),
                true,
                "Vertices set doesn't contain {v}"
            );
        }

        // Same squares
        let square1 = Square::new(4, 1, 6, 9);
        let square2 = Square::new(6, 9, 4, 1);
        let mut hasher1 = DefaultHasher::new();
        let mut hasher2 = DefaultHasher::new();

        square1.hash(&mut hasher1);
        square2.hash(&mut hasher2);
        assert_eq!(hasher1.finish(), hasher2.finish());
    }

    pub fn squares_to_grid(squares_info: &Vec<((i32, i32), Square)>) -> HashMap<(i32, i32), u32> {
        // Y grows up.
        // lower-left (square.d) == pos. Clockwise from square.a

        // pos = (0, 0)
        //
        //(0,1)       (1,1)
        //  a --------- b
        //  |           |
        //  |           |
        //  |           |
        //  d --------- c
        //(0,0)       (1,0)

        let mut grid = HashMap::<(i32, i32), u32>::new();
        for (pos, square) in squares_info {
            println!("pos [{:?}] square [{:?}]", &pos, &square);
            for (offset, node) in [
                ((0, 1), square.a),
                ((1, 1), square.b),
                ((1, 0), square.c),
                ((0, 0), square.d),
            ] {
                let coord = (pos.0 + offset.0, pos.1 + offset.1);

                // println!(
                //     "   node [{:?}] offset [{:?}] => coord [{:?}]",
                //     &node, &offset, &coord
                // );
                if let Some(old) = grid.insert(coord, node) {
                    assert!(old == node, "Mismatched nodes for position");
                }
            }
        }
        grid
    }

    #[test]
    fn part2() {
        // id 1 (11,20)
        // id 2 (10,22)
        // id 3 (12,20)

        // id 7 -> (12,22)

        // 4--9--2
        // |  |  |
        // 1--6--5
        // |  |  |
        // 3--8--7

        let test_edges = vec!["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];

        let mut edges = vec![];
        for line in test_edges {
            edges.append(&mut parse_line(&line).expect("Invalid input"));
        }

        assert_eq!(edges.len(), 12);
        assert_eq!(Vertex::from_edges(&Edge::new(9, 4), &Edge::new(3, 1)), None);

        let vertices_set = edges_to_vertices(&edges);

        assert_eq!(vertices_set.len(), 22);

        assert_eq!(
            Square::from_vertices(&Vertex::new(1, 4, 9), &Vertex::new(1, 6, 9)),
            Some(Square::new(1, 4, 9, 6))
        );

        assert_eq!(
            Square::from_vertices(&Vertex::new(1, 6, 9), &Vertex::new(1, 4, 9)),
            Some(Square::new(1, 6, 9, 4))
        );

        assert_eq!(
            Square::from_vertices(&Vertex::new(9, 6, 1), &Vertex::new(1, 4, 9)),
            Some(Square::new(9, 6, 1, 4))
        );

        // Same vertex
        assert_eq!(
            Square::from_vertices(&Vertex::new(1, 4, 9), &Vertex::new(1, 4, 9)),
            None,
        );

        // partially connected
        assert_eq!(
            Square::from_vertices(&Vertex::new(1, 4, 9), &Vertex::new(1, 6, 8)),
            None,
        );

        // unconnected
        assert_eq!(
            Square::from_vertices(&Vertex::new(1, 4, 2), &Vertex::new(3, 4, 5)),
            None,
        );

        // Squares are equal
        assert_eq!(
            Square::from_vertices(&Vertex::new(9, 6, 1), &Vertex::new(1, 4, 9))
                == Square::from_vertices(&Vertex::new(9, 6, 1), &Vertex::new(1, 4, 9)),
            true,
        );
        assert_eq!(
            Square::from_vertices(&Vertex::new(6, 1, 4), &Vertex::new(4, 9, 6))
                == Square::from_vertices(&Vertex::new(9, 6, 1), &Vertex::new(1, 4, 9)),
            true,
        );

        // Reversed square
        assert_eq!(
            Square::from_reversed(&Square::new(1, 2, 3, 4)),
            Square::new(1, 4, 3, 2)
        );

        let squares_set = vertices_to_squares(&vertices_set);

        let squares_info = match_squares(squares_set);

        assert_eq!(squares_info.len(), 4);

        let grid = squares_to_grid(&squares_info);

        let mut grid_by_node = HashMap::<u32, Position2d>::new();
        for ((x, y), v) in grid.iter() {
            grid_by_node.insert(*v, Position2d::new(*x, *y));
        }

        for (k, v) in grid_by_node.iter() {
            println!("k [{:?}] v [{:?}]", k, v);
        }
        let pos1 = grid_by_node.get(&1).unwrap().clone();
        let pos2 = grid_by_node.get(&2).unwrap().clone();
        let pos3 = grid_by_node.get(&3).unwrap().clone();

        let want1 = Position2d::new(11, 20);
        let want2 = Position2d::new(10, 22);
        let want3 = Position2d::new(12, 20);

        let offset1 = want1 - pos1;
        let offset2 = want2 - pos2;
        let offset3 = want3 - pos3;
        println!("Offset1: {:?}", offset1);
        println!("Offset2: {:?}", offset2);
        println!("Offset3: {:?}", offset3);

        let offset_x = want2.x - want1.x;
        let unit_x = (pos2.x - pos1.x) / offset_x;
        println!("Unit_X:   {:?}", unit_x);
        println!("Offset_X: {:?}", offset_x);

        let offset_y = want2.y - want1.y;
        let unit_y = (pos2.y - pos1.y) / offset_y;
        println!("Unit_Y: {:?}", unit_y);
        println!("Offset_Y: {:?}", offset_y);

        assert_eq!((pos3.x - pos1.x) / (want3.x - want1.x), unit_x);
        assert_eq!((pos3.y - pos2.y) / (want3.y - want2.y), unit_y);

        let mut new_grid = HashMap::<u32, Position2d>::new();
        for (node, pos) in grid_by_node.iter() {
            new_grid.insert(*node, Position2d::new(pos.x * offset_x, pos.y * offset_y));
        }

        //dbg!(&new_grid);

        println!("1: {:?}", pos1);
        println!("2: {:?}", pos2);
        println!("3: {:?}", pos3);

        assert_eq!(grid_by_node.get(&1), Some(&want1));
        assert_eq!(grid_by_node.get(&2), Some(&want2));
        assert_eq!(grid_by_node.get(&1), Some(&want3));
    }
}
