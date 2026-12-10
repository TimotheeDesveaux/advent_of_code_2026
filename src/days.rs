use std::{fmt::Display, fs, path::Path, time::Instant};

use anyhow::Context;

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;

pub trait Day {
    type Input;
    fn parse(input_string: &str) -> Self::Input;

    type Output1: Display;
    fn part_one(input: &Self::Input) -> Self::Output1;

    type Output2: Display;
    fn part_two(input: &Self::Input) -> Self::Output2;

    fn parse_file(path: impl AsRef<Path>) -> anyhow::Result<Self::Input> {
        let input_string = fs::read_to_string(path).context("reading the input file")?;
        let input = Self::parse(&input_string);
        Ok(input)
    }

    fn run_day(path: impl AsRef<Path>) -> anyhow::Result<()> {
        let input = Self::parse_file(path)?;

        let before1 = Instant::now();
        println!("Part 1: {}", Self::part_one(&input));
        println!("Part 1 took {:?}", before1.elapsed());
        let before2 = Instant::now();
        println!("Part 2: {}", Self::part_two(&input));
        println!("Part 2 took {:?}", before2.elapsed());
        Ok(())
    }
}
