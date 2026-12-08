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

type Instructions = HashMap<String, Instruction>;

#[derive(Debug, Clone)]
pub enum Instruction {
    At((i32, i32)),
    From((i32, i32), String),
    Between(String, String),
}

impl Instruction {
    fn coordinates(&self, instructions: &Instructions) -> (i32, i32) {
        match self {
            Instruction::At(coord) => *coord,
            Instruction::From((rel_x, rel_y), from) => {
                let (x, y) = instructions[from].coordinates(instructions);
                (x + rel_x, y + rel_y)
            }
            Instruction::Between(a, b) => {
                let coord_a = instructions[a].coordinates(instructions);
                let coord_b = instructions[b].coordinates(instructions);
                ((coord_a.0 + coord_b.0) / 2, (coord_a.1 + coord_b.1) / 2)
            }
        }
    }
}

impl Day for Day07 {
    type Input = HashMap<String, Instruction>;
    fn parse(input_string: &str) -> Self::Input {
        separated_list0(newline, instruction)
            .parse(input_string)
            .unwrap()
            .1
            .into_iter()
            .collect()
    }

    type Output1 = String;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        let shovel_location = input["SHOVEL"].coordinates(input);
        format!("{},{}", shovel_location.0, shovel_location.1)
    }

    type Output2 = String;
    fn part_two(input: &Self::Input) -> Self::Output2 {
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
        |(loc, _, between1, _, between2)| {
            (
                String::from(loc),
                Instruction::Between(String::from(between1), String::from(between2)),
            )
        },
    )
    .parse(input)
}
