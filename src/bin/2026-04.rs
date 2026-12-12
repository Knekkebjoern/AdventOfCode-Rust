use std::collections::HashSet;

use adventofcode_rust::utils::{file::read_to_lines, string::*};

const YEAR: &str = "2026";
const DAY: &str = "04";

fn main() {
    let data = parse_data(format!("data/{YEAR}-{DAY}.txt")).expect("Invalid input data");
    println!("Part 1: {:?}", day01(&data));
    println!("Part 2: {:?}", day02(&data));
}

fn parse_data(filename: String) -> Result<Vec<String>, std::io::Error> {
    read_to_lines(filename)
}

fn print_barcode(instructions: &str, length: usize) -> String {
    repeatedly(instructions, length)
}

fn barcodes_match(a: &str, b: &str) -> bool {
    if a.len() == b.len() {
        //dbg!(a, b);

        let a: Vec<char> = a.chars().collect();
        let b: Vec<char> = b.chars().collect();

        for i in 0..a.len() {
            if a[i] != '?' && b[i] != '?' && a[i] != b[i] {
                return false;
            }
        }
        return true;
    }

    false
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

    // Input is only '?'s so any one letter matches
    if alphabet.is_empty() {
        return 1;
    }

    //dbg!(&alphabet);

    for length in alphabet.len()..=input.len() {
        let permutations = permutations(&alphabet, length);

        //dbg!(&permutations);

        for permutation in permutations {
            let printout = print_barcode(&permutation, input.len());

            if barcodes_match(&printout, &input) {
                //dbg!("MATCH: ", &permutation);
                return permutation.len();
            }
        }
    }
    0
}

fn day01(data: &Vec<String>) -> usize {
    let mut sum = 0;

    for s in data {
        sum += find_shortest(s.to_string());
    }
    sum
}

fn day02(grid: &Vec<String>) -> u32 {
    0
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
