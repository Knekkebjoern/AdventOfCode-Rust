use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

const YEAR: &str = "2026";
const DAY: &str = "01";

fn main() {
    let data = parse_data(format!("data/{YEAR}-{DAY}.txt")).expect("Invalid input data");
    println!("Day 1: {:?}", day01(&data));
    println!("Day 2: {:?}", day02(&data));
}

fn parse_data(filename: String) -> Result<Vec<u32>, std::io::Error> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut data = vec![];
    for line in reader.lines() {
        let line = line?;
        data.push(line.parse::<u32>().unwrap());
    }

    Ok(data)
}

fn day01(data: &Vec<u32>) -> u32 {
    let mut m: HashMap<&u32, u32> = HashMap::new();
    for d in data {
        *m.entry(&d).or_default() += 1;
    }
    let mut arr: Vec<(&u32, u32)> = m.into_iter().collect();
    arr.sort_by(|a, b| a.1.cmp(&b.1));
    let last_3 = &arr[arr.len().saturating_sub(3)..];
    last_3.into_iter().fold(1, |res, (k, _v)| res * *k)
}

fn day02(data: &Vec<u32>) -> u32 {
    let mut m: HashMap<&u32, u32> = HashMap::new();
    for d in data {
        *m.entry(&d).or_default() += 1;
    }
    let mut arr: Vec<(&u32, u32)> = m.into_iter().collect();
    arr.sort_by(|a, b| a.1.cmp(&b.1));
    let first_3 = &arr[0..3];
    first_3.into_iter().fold(1, |res, (k, _v)| res * *k)
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn part1() {
        let filename = format!("data/{YEAR}-{DAY}-example.txt");
        let data = parse_data(filename).unwrap();
        assert_eq!(day01(&data), 186276);
    }

    #[test]
    fn part2() {
        let filename = format!("data/{YEAR}-{DAY}-example.txt");
        let data = parse_data(filename).unwrap();
        assert_eq!(day02(&data), 193050);
    }
}
