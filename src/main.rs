mod days;

use anyhow::{Result, bail};
use clap::Parser;

use crate::days::{Day, day01, day02, day03, day04, day05, day06, day07, day08};

#[derive(Parser, Debug)]
#[command(about)]
struct Args {
    #[arg(short, long)]
    day: u8,

    #[arg(short, long, default_value_t = false)]
    example: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    run_day(args.day, args.example)
}

fn run_day(day: u8, example: bool) -> Result<()> {
    println!("======== DAY {day} ========");
    let input_file = if example {
        "inputs/example.txt".into()
    } else {
        format!("inputs/day{day:02}.txt")
    };

    match day {
        1 => day01::Day01::run_day(input_file),
        2 => day02::Day02::run_day(input_file),
        3 => day03::Day03::run_day(input_file),
        4 => day04::Day04::run_day(input_file),
        5 => day05::Day05::run_day(input_file),
        6 => day06::Day06::run_day(input_file),
        7 => day07::Day07::run_day(input_file),
        8 => day08::Day08::run_day(input_file),
        d => bail!("provided unsupported day {d}"),
    }
}
