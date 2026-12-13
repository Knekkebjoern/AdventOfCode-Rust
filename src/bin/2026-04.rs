use std::{cmp::min, collections::HashSet};

use adventofcode_rust::utils::file::{read_to_lines, read_to_string};

const YEAR: &str = "2026";
const DAY: &str = "04";

fn main() {
    let filename = format!("data/{YEAR}-{DAY}.txt");
    println!("Part 1: {:?}", day01(&filename));
    println!("Part 2: {:?}", day02(&filename));
}

#[derive(Debug)]
struct AlphabetCandidates {
    collapsed: Option<char>,
}

impl AlphabetCandidates {
    pub fn new() -> Self {
        Self { collapsed: None }
    }

    pub fn collapse(&mut self, c: char) -> bool {
        match self.collapsed {
            Some(v) => c == v,
            None => {
                self.collapsed = Some(c);
                true
            }
        }
    }
}

#[derive(Debug)]
struct Collapsible {
    valid: bool,
    data: Vec<AlphabetCandidates>,
}

impl Collapsible {
    pub fn new(length: usize) -> Self {
        let mut data = vec![];
        for _ in 0..length {
            data.push(AlphabetCandidates::new());
        }

        Self { data, valid: true }
    }

    pub fn valid(&self) -> bool {
        self.valid
    }

    pub fn refine(&mut self, s: &str) {
        for (i, c) in s.chars().enumerate() {
            if c != '?' {
                let at_pos = &mut self.data[i];
                if !at_pos.collapse(c) {
                    self.valid = false;
                }
            }
        }
    }
}

fn find_shortest(input: String) -> usize {
    if input.is_empty() {
        return 0;
    }

    let alphabet = input
        .chars()
        .filter(|c| *c != '?')
        .fold(HashSet::new(), |mut acc, c| {
            acc.insert(c.clone());
            acc
        })
        .into_iter()
        .fold(vec![], |mut acc, c| {
            acc.push(c);
            acc
        });

    if alphabet.is_empty() {
        return 1;
    }

    for length in alphabet.len()..=input.len() {
        let mut collapsible = Collapsible::new(length);
        let mut i = 0;

        while collapsible.valid() && i <= input.len() {
            let s = &input[i..min(i + length, input.len())];
            collapsible.refine(s);
            i += length;
        }
        if collapsible.valid() {
            return length;
        }
    }
    0
}

fn day01(filename: &str) -> usize {
    let data = read_to_lines(filename.to_string()).expect("Invalid file");
    let mut sum = 0;

    for s in data {
        sum += find_shortest(s);
    }
    sum
}

fn day02(filename: &str) -> usize {
    let data = read_to_string(filename.to_string()).expect("Invalid file");

    find_shortest(data.to_string())
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn part1() {
        let data = vec![
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (s, l) in data {
            assert_eq!(find_shortest(s.to_string()), l);
        }
    }

    #[test]
    fn part2() {
        let data = vec![(
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
            16,
        )];

        for (s, l) in data {
            assert_eq!(find_shortest(s.to_string()), l);
        }
    }
}
