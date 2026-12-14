use adventofcode_rust::utils::file::read_to_string;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take_until},
    multi::many0,
    sequence::delimited,
};

const YEAR: &str = "2026";
const DAY: &str = "05";

fn main() {
    let filename = format!("data/{YEAR}-{DAY}.txt");
    let data = parse_data(filename).expect("Invalid input");

    println!("Part 1: {:?}", day01(&data));
    println!("Part 2: {:?}", day02(&data));
}

fn parse_divide(input: &str) -> IResult<&str, Instruction> {
    dbg!("divide", input);
    let (rest, _) = tag("/")(input)?;
    match i32::from_str_radix(rest, 10) {
        Ok(v) => Ok((rest, Instruction::Divide(v))),
        Err(e) => Err<e>,
    }


}

fn parse_multiply(input: &str) -> IResult<&str, Instruction> {
    dbg!("multiply", input);
    let (rest, _) = tag("*").parse(input)?;
    //let (rest, v) = take_while(alpha1)(rest);

    Ok((rest, Instruction::Multiply(1)))
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    let (rest, s) = delimited(tag("["), take_until("]"), tag("]")).parse(input)?;

    let (_, instruction) = alt((parse_divide, parse_multiply)).parse(s)?;
    Ok((rest, instruction))
}

fn parse_data(filename: String) -> Result<Vec<Instruction>, std::io::Error> {
    let s = read_to_string(filename)?;
    let (_rest, instructions) = many0(parse_instruction).parse(&s).expect("Invalid input");

    Ok(instructions)
}

#[derive(Debug, PartialEq)]
enum Instruction {
    Append(i32),       // [A]
    Multiply(i32),     // [*A]
    Divide(i32),       // [/A]
    Replace(i32, i32), // [A->B]
    Octal,             // [oct]
    Backspace,         // [bksp]
}

fn day01(instructions: &[Instruction]) -> usize {
    0
}

fn day02(instructions: &[Instruction]) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn parsing() {
        assert_eq!(
            Ok(("", Instruction::Divide(10))),
            parse_instruction("[/10]")
        );
    }

    #[test]
    fn part1() {}

    #[test]
    fn part2() {}
}
