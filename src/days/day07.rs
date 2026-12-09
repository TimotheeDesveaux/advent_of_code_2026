use std::collections::HashMap;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, alpha1, char, newline},
    combinator::map,
    multi::separated_list0,
};

use crate::days::Day;

pub struct Day07;

type Instructions = HashMap<String, Vec<Instruction>>;

#[derive(Debug, Clone)]
pub enum Instruction {
    At((i32, i32)),
    From((i32, i32), String),
    Between(String, String),
}

impl Day for Day07 {
    type Input = Instructions;
    fn parse(input_string: &str) -> Self::Input {
        let instructions: Vec<_> = separated_list0(newline, instruction)
            .parse(input_string)
            .unwrap()
            .1
            .into_iter()
            .collect();

        let mut input: Self::Input = HashMap::new();
        instructions
            .into_iter()
            .for_each(|(loc, instruction)| input.entry(loc).or_default().push(instruction));
        input
    }

    type Output1 = String;
    fn part_one(instructions: &Self::Input) -> Self::Output1 {
        let shovel_location = find_coordinates("SHOVEL", &instructions).unwrap();
        format!("{},{}", shovel_location.0, shovel_location.1)
    }

    type Output2 = String;
    fn part_two(instructions: &Self::Input) -> Self::Output2 {
        todo!()
    }
}

fn instruction(input: &str) -> IResult<&str, (String, Instruction)> {
    alt((at, from, between)).parse(input)
}

fn at(input: &str) -> IResult<&str, (String, Instruction)> {
    map(
        (
            alpha1,
            tag(" is at "),
            complete::i32,
            char(','),
            complete::i32,
        ),
        |(loc, _, x, _, y)| (String::from(loc), Instruction::At((x, y))),
    )
    .parse(input)
}

fn from(input: &str) -> IResult<&str, (String, Instruction)> {
    map(
        (
            alpha1,
            tag(" is "),
            complete::i32,
            char(','),
            complete::i32,
            tag(" from "),
            alpha1,
        ),
        |(loc, _, rel_x, _, rel_y, _, from)| {
            (
                String::from(loc),
                Instruction::From((rel_x, rel_y), String::from(from)),
            )
        },
    )
    .parse(input)
}

fn between(input: &str) -> IResult<&str, (String, Instruction)> {
    map(
        (alpha1, tag(" is between "), alpha1, tag(" and "), alpha1),
        |(loc, _, a, _, b)| {
            (
                String::from(loc),
                Instruction::Between(String::from(a), String::from(b)),
            )
        },
    )
    .parse(input)
}

fn find_coordinates(loc: &str, instructions: &Instructions) -> Option<(i32, i32)> {
    instructions
        .get(loc)?
        .iter()
        .find_map(|instruction| instruction.coordinates(instructions))
}

impl Instruction {
    fn coordinates(&self, instructions: &Instructions) -> Option<(i32, i32)> {
        match self {
            Instruction::At(coord) => Some(*coord),
            Instruction::From((rel_x, rel_y), from) => {
                let (x, y) = find_coordinates(from, instructions)?;
                Some((x + rel_x, y + rel_y))
            }
            Instruction::Between(a, b) => {
                let coord_a = find_coordinates(a, instructions)?;
                let coord_b = find_coordinates(b, instructions)?;
                Some(((coord_a.0 + coord_b.0) / 2, (coord_a.1 + coord_b.1) / 2))
            }
        }
    }
}
