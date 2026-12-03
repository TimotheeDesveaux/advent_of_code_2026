use crate::days::Day;

pub struct Day03;

#[derive(PartialEq)]
pub enum Tile {
    Ground,
    Tree,
}

impl Day for Day03 {
    type Input = Vec<Vec<Tile>>;
    fn parse(input_string: &str) -> Self::Input {
        input_string
            .lines()
            .map(|row| {
                row.chars()
                    .map(|c| match c {
                        '#' => Tile::Tree,
                        '.' => Tile::Ground,
                        _ => unreachable!(),
                    })
                    .collect()
            })
            .collect()
    }

    type Output1 = u32;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        let mut nb_squares = 0;

        for i in 0..input.len() {
            for j in 0..input[i].len() {
                if input[i][j] == Tile::Tree {
                    nb_squares += count_number_of_squares(input, i, j);
                }
            }
        }

        nb_squares
    }

    type Output2 = u32;
    fn part_two(input: &Self::Input) -> Self::Output2 {
        0
    }
}

fn count_number_of_squares(input: &Vec<Vec<Tile>>, line: usize, column: usize) -> u32 {
    let mut nb_squares = 0;

    for i in column + 1..input[line].len() {
        if input[line][i] == Tile::Tree {
            let dist = i - column;
            if line + dist < input.len()
                && input[line + dist][column] == Tile::Tree
                && input[line + dist][i] == Tile::Tree
            {
                nb_squares += 1;
            }
        }
    }

    nb_squares
}
