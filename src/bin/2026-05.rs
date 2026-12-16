use std::collections::HashSet;

use adventofcode_rust::utils::file::read_to_string;
use itertools::{Itertools, repeat_n};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take_until},
    character::complete::{anychar, space0},
    multi::many0,
    sequence::delimited,
};

const YEAR: &str = "2026";
const DAY: &str = "05";

fn main() {
    let filename = format!("data/{YEAR}-{DAY}.txt");
    let s = read_to_string(filename).expect("Can't read file");

    let instructions = parse_data(&s).expect("Invalid input");

    println!("Part 1: {:?}", day01(&instructions));
    println!("Part 2: {:?}", day02(&instructions));
}

fn from_int(input: &str) -> Result<i32, std::num::ParseIntError> {
    i32::from_str_radix(input, 10)
}

fn single_digit(input: &str) -> IResult<&str, (char, i32)> {
    if input.len() != 1 {
        return Err(nom::Err::Error(nom::error::Error::new(
            "",
            nom::error::ErrorKind::Eof,
        )));
    }

    let c: char = input.chars().collect::<Vec<char>>()[0];
    if let Ok(d) = from_int(&c.to_string()) {
        Ok(("", (c, d)))
    } else {
        Err(nom::Err::Error(nom::error::Error::new(
            "",
            nom::error::ErrorKind::Eof,
        )))
    }
}

fn parse_append(input: &str) -> IResult<&str, Instruction> {
    let (rest, (c, _d)) = single_digit.parse(input)?;

    Ok((rest, Instruction::Append(c)))
}

fn parse_divide(input: &str) -> IResult<&str, Instruction> {
    let (rest, (_, (_c, d))) = (tag("/"), single_digit).parse(input)?;
    Ok((rest, Instruction::Divide(d)))
}

fn parse_multiply(input: &str) -> IResult<&str, Instruction> {
    let (rest, _) = tag("*")(input)?;
    match from_int(rest) {
        Ok(v) => Ok((rest, Instruction::Multiply(v))),
        Err(_) => panic!("Can't parse int"),
    }
}

fn parse_replace(input: &str) -> IResult<&str, Instruction> {
    let (rest, (a, _, b)) = (anychar, tag("->"), anychar).parse(input)?;

    Ok((rest, Instruction::Replace(a, b)))
}

fn parse_octal(input: &str) -> IResult<&str, Instruction> {
    let (rest, _) = tag("oct")(input)?;

    Ok((rest, Instruction::Octal))
}

fn parse_backspace(input: &str) -> IResult<&str, Instruction> {
    let (rest, _) = tag("bksp")(input)?;

    Ok((rest, Instruction::Backspace))
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    let (rest, _) = space0.parse(input)?;
    let (rest, s) = delimited(tag("["), take_until("]"), tag("]")).parse(rest)?;

    let (_, instruction) = alt((
        parse_append,
        parse_divide,
        parse_multiply,
        parse_replace,
        parse_octal,
        parse_backspace,
    ))
    .parse(s)?;
    Ok((rest, instruction))
}

fn parse_data(data: &str) -> Result<Vec<Instruction>, std::io::Error> {
    let (_rest, instructions) = many0(parse_instruction)
        .parse(&data)
        .expect("Invalid input");

    Ok(instructions)
}

#[derive(Debug, PartialEq, Clone)]
enum Instruction {
    Append(char),        // [A]
    Multiply(i32),       // [*A]
    Divide(i32),         // [/A]
    Replace(char, char), // [A->B]
    Octal,               // [oct]
    Backspace,           // [bksp]
}

fn day01(instructions: &Vec<Instruction>) -> i32 {
    total_sum_n_presses(instructions, 3)
}

fn day02(instructions: &Vec<Instruction>) -> i32 {
    total_sum_all(instructions)
}

struct Oven {
    d: i32,
    s: String,
}

impl Oven {
    pub fn new() -> Self {
        Self {
            d: 0,
            s: "0".to_string(),
        }
    }

    pub fn compute(&mut self, instructions: Vec<&Instruction>) {
        for instruction in instructions.iter() {
            match instruction {
                Instruction::Append(c) => {
                    let new_s = if self.d == 0 {
                        c.to_string()
                    } else {
                        let mut s = self.s.clone();
                        s.push(*c);
                        s
                    };
                    if new_s.len() <= 4 {
                        self.s = new_s;
                        self.d = i32::from_str_radix(&self.s, 10).expect("Failed to parse");
                    }
                }
                Instruction::Multiply(d) => {
                    let new_d = self.d * d;
                    let new_s = format!("{}", new_d);
                    if new_s.len() <= 4 {
                        self.d = new_d;
                        self.s = new_s;
                    }
                }
                Instruction::Divide(d) => {
                    self.d /= d;
                    self.s = format!("{}", self.d);
                }
                Instruction::Replace(a, b) => {
                    self.s = self.s.replace(*a, &b.to_string());
                    self.d = i32::from_str_radix(&self.s, 10).expect("Failed to parse");
                }
                Instruction::Octal => {
                    let new_s = format!("{:o}", self.d);
                    if new_s.len() <= 4 {
                        self.s = new_s;
                        self.d = i32::from_str_radix(&self.s, 10).expect("Failed to parse");
                    }
                }
                Instruction::Backspace => {
                    if self.s.len() == 1 {
                        self.s = "0".to_string();
                        self.d = 0;
                    } else {
                        self.s = self.s[0..self.s.len() - 1].to_string();
                        self.d = i32::from_str_radix(&self.s, 10).expect("Failed to parse");
                    }
                }
            }
        }
    }
}

fn process_buttons(instructions: Vec<&Instruction>) -> i32 {
    let mut oven = Oven::new();
    oven.compute(instructions);

    oven.d
}

fn total_sum_n_presses(instructions: &Vec<Instruction>, presses: usize) -> i32 {
    let mut vals = HashSet::<i32>::new();

    for combination in repeat_n(instructions.iter(), presses).multi_cartesian_product() {
        let d = process_buttons(combination);

        if d != 0 {
            vals.insert(d);
        }
    }

    vals.iter().fold(0, |acc, v| acc + *v)
}

fn total_sum_all(instructions: &Vec<Instruction>) -> i32 {
    let mut results = HashSet::<i32>::new();

    let mut candidates: Vec<(i32, Vec<&Instruction>)> =
        instructions.iter().map(|i| (0 as i32, vec![i])).collect();

    while !candidates.is_empty() {
        if let Some((prev_d, candidate)) = candidates.pop() {
            let d = process_buttons(candidate.clone());
            if d != prev_d && !results.contains(&d) {
                results.insert(d);
                for instruction in instructions {
                    let mut new_candidate = candidate.clone();
                    new_candidate.push(instruction);
                    candidates.push((d, new_candidate));
                }
            }
        }
    }
    let x = results.iter().fold(0, |acc, x| acc + *x);
    x
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn parsing() {
        assert_eq!(Ok(("", Instruction::Append('4'))), parse_instruction("[4]"));

        assert_eq!(Ok(("", Instruction::Divide(2))), parse_instruction("[/2]"));

        assert_eq!(
            Ok(("", Instruction::Multiply(2))),
            parse_instruction("[*2]")
        );

        assert_eq!(
            Ok(("", Instruction::Replace('2', '3'))),
            parse_instruction("[2->3]")
        );

        assert_eq!(Ok(("", Instruction::Octal)), parse_instruction("[oct]"));
        assert_eq!(
            Ok(("", Instruction::Backspace)),
            parse_instruction("[bksp]")
        );
    }

    #[test]
    fn part1() {
        let buttons = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let instructions = parse_data(buttons).expect("");

        let refs = instructions.iter().map(|i| i).collect();

        assert_eq!(
            vec![
                &Instruction::Append('9'),
                &Instruction::Multiply(9),
                &Instruction::Divide(2),
                &Instruction::Replace('1', '9'),
                &Instruction::Octal,
                &Instruction::Backspace
            ],
            refs
        );

        let res = process_buttons(refs);
        assert_eq!(5, res);

        let res = process_buttons(vec![
            &Instruction::Append('9'),
            &Instruction::Append('9'),
            &Instruction::Append('9'),
        ]);
        assert_eq!(999, res);

        let res = process_buttons(vec![
            &Instruction::Append('9'),
            &Instruction::Append('9'),
            &Instruction::Multiply(9),
        ]);
        assert_eq!(891, res);

        let res = process_buttons(vec![
            &Instruction::Append('9'),
            &Instruction::Multiply(9),
            &Instruction::Append('9'),
        ]);
        assert_eq!(819, res);

        let res = process_buttons(vec![
            &Instruction::Append('4'),
            &Instruction::Append('0'),
            &Instruction::Append('9'),
            &Instruction::Append('6'),
            &Instruction::Multiply(2),
        ]);
        assert_eq!(8192, res);

        let res = process_buttons(vec![
            &Instruction::Append('4'),
            &Instruction::Append('0'),
            &Instruction::Append('9'),
            &Instruction::Append('6'),
            &Instruction::Multiply(2),
            &Instruction::Multiply(2), // len() > 4
        ]);
        assert_eq!(8192, res);

        assert_eq!(4268, total_sum_n_presses(&instructions, 3));
    }

    #[test]
    fn part2() {
        let buttons = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        //let buttons = "[9] [*9] [/2]";
        let instructions = parse_data(buttons).expect("");

        assert_eq!(35332647, total_sum_all(&instructions));
    }
}
