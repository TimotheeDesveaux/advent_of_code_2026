use crate::days::Day;

pub struct Day04;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

fn check_instructions(barcode: &Vec<Color>, instructions: &mut [Color]) -> bool {
    barcode.chunks(instructions.len()).all(|chunk| {
        for i in 0..chunk.len() {
            if chunk[i] == Color::Unknown {
                continue;
            }

            if instructions[i] == Color::Unknown {
                instructions[i] = chunk[i];
                continue;
            }

            if instructions[i] != chunk[i] {
                return false;
            }
        }

        true
    })
}

fn get_minimum_number_of_instructions(barcode: &Vec<Color>) -> usize {
    for i in 1..barcode.len() {
        let mut instructions = barcode[..i].to_vec();

        if check_instructions(barcode, &mut instructions[..]) {
            return i;
        }
    }

    barcode.len()
}

impl Day for Day04 {
    type Input = Vec<Vec<Color>>;
    fn parse(input_string: &str) -> Self::Input {
        input_string
            .lines()
            .map(|l| {
                l.chars()
                    .map(|c| match c {
                        'r' => Color::Red,
                        'o' => Color::Orange,
                        'y' => Color::Yellow,
                        'g' => Color::Green,
                        'b' => Color::Blue,
                        'v' => Color::Violet,
                        '?' => Color::Unknown,
                        _ => unreachable!(),
                    })
                    .collect()
            })
            .collect()
    }

    type Output1 = usize;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        input.iter().map(get_minimum_number_of_instructions).sum()
    }

    type Output2 = usize;
    fn part_two(input: &Self::Input) -> Self::Output2 {
        let barcode: Vec<Color> = input.iter().cloned().flatten().collect();

        get_minimum_number_of_instructions(&barcode)
    }
}
