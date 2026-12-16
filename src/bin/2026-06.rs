use std::collections::{HashMap, HashSet};

use adventofcode_rust::utils::file::read_to_lines;
use nom::{
    IResult, Parser, bytes::complete::tag, character::complete::digit1, combinator::map_res,
    multi::separated_list1,
};

const YEAR: &str = "2026";
const DAY: &str = "06";

fn main() {
    let filename = format!("data/{YEAR}-{DAY}.txt");

    let mut edges = vec![];
    for line in read_to_lines(filename).unwrap() {
        edges.append(&mut parse_line(&line).expect("Invalid input"));
    }

    println!("Part 1: {:?}", day01(&edges));
    println!("Part 2: {:?}", day02(&edges));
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

#[derive(Debug, Clone, Hash, PartialEq)]
struct Edge {
    pub a: u32,
    pub b: u32,
}

fn day01(edges: &Vec<Edge>) -> u32 {
    let mut graph = Graph::new(edges.clone());
    while graph.shrink() != 0 {
        // dbg!(&graph);
        // println!("Graph count: {:?}", graph.edges.len());
    }

    let m = graph.max_connections();
    assert_eq!(m.len(), 1);
    m[0]
}

fn day02(edges: &Vec<Edge>) -> u32 {
    0
}

impl Edge {
    pub fn new(a: u32, b: u32) -> Self {
        Self { a, b }
    }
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

#[cfg(test)]
mod tests {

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
    fn part2() {}
}
