mod days;

use anyhow::{Result, bail};
use clap::Parser;

use crate::days::{Day, day01, day02, day03, day04};

#[derive(Parser, Debug)]
#[command(about)]
struct Args {
    #[arg(short, long)]
    day: u8,

    #[arg(short, long)]
    example: Option<u8>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    run_day(args.day, args.example)
}

fn run_day(day: u8, example: Option<u8>) -> Result<()> {
    println!("======== DAY {day} ========");
    let input_file = if let Some(example_number) = example {
        format!("example_inputs/day{day:02}/example{example_number:02}.txt")
    } else {
        format!("inputs/day{day:02}.txt")
    };

    match day {
        1 => day01::Day01::run_day(input_file),
        2 => day02::Day02::run_day(input_file),
        3 => day03::Day03::run_day(input_file),
        4 => day04::Day04::run_day(input_file),
        d => bail!("provided unsupported day {d}"),
    }
}
