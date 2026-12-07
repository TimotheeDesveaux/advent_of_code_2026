use std::collections::HashSet;

use itertools::{Itertools, repeat_n};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, char, multispace1},
    combinator::map,
    multi::separated_list0,
    sequence::delimited,
};

use crate::days::Day;

pub struct Day05;

type Operation = Box<dyn Fn(u32) -> u32>;

fn number(input: &str) -> IResult<&str, Operation> {
    map(complete::u32, |a| -> Operation {
        Box::new(move |n| n * 10 + a)
    })
    .parse(input)
}

fn multiply(input: &str) -> IResult<&str, Operation> {
    let (input, _) = char('*')(input)?;
    map(complete::u32, |a| -> Operation { Box::new(move |n| n * a) }).parse(input)
}

fn divide(input: &str) -> IResult<&str, Operation> {
    let (input, _) = char('/')(input)?;
    map(complete::u32, |a| -> Operation { Box::new(move |n| n / a) }).parse(input)
}

fn replace(input: &str) -> IResult<&str, Operation> {
    map(
        (complete::u32, tag("->"), complete::u32),
        |(a, _, b)| -> Operation {
            Box::new(move |mut n| {
                if n == 0 && a == 0 {
                    return b;
                }

                let mut res = 0;
                let mut power = 1;
                while n > 0 {
                    let x = n % 10;
                    res += if x == a { b } else { x } * power;
                    n /= 10;
                    power *= 10;
                }
                res
            })
        },
    )
    .parse(input)
}

fn octal(input: &str) -> IResult<&str, Operation> {
    let (input, _) = tag("oct")(input)?;

    Ok((
        input,
        Box::new(|mut n| {
            let mut res = 0;
            let mut power = 1;
            while n > 0 {
                res += (n % 8) * power;
                n /= 8;
                power *= 10;
            }
            res
        }),
    ))
}

fn backspace(input: &str) -> IResult<&str, Operation> {
    let (input, _) = tag("bksp")(input)?;

    Ok((input, Box::new(|n| n / 10)))
}

fn operations(input: &str) -> IResult<&str, Operation> {
    delimited(
        char('['),
        alt((multiply, divide, replace, octal, backspace, number)),
        char(']'),
    )
    .parse(input)
}

fn explore_reachable(n: u32, operations: &Vec<Operation>, found: &mut HashSet<u32>) {
    if found.contains(&n) || n > 9999 {
        return;
    }
    found.insert(n);

    for op in operations {
        explore_reachable(op(n), operations, found);
    }
}

impl Day for Day05 {
    type Input = Vec<Operation>;
    fn parse(input_string: &str) -> Self::Input {
        separated_list0(multispace1, operations)
            .parse(input_string)
            .unwrap()
            .1
    }

    type Output1 = u32;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        (0..=3)
            .flat_map(|i| repeat_n(input, i).multi_cartesian_product())
            .map(|operations| operations.iter().fold(0, |acc, op| op(acc)))
            .unique()
            .sum()
    }

    type Output2 = u32;
    fn part_two(input: &Self::Input) -> Self::Output2 {
        let mut found = HashSet::new();

        explore_reachable(0, input, &mut found);

        found.iter().sum()
    }
}
