use itertools::Itertools;

use crate::days::Day;

pub struct Day08;

#[derive(Debug)]
pub struct Input {
    seed: String,
    start: usize,
    length: usize,
}

impl Day for Day08 {
    type Input = Input;
    fn parse(input_string: &str) -> Self::Input {
        let (seed, start, length) = input_string.lines().next_tuple().unwrap();

        Input {
            seed: seed.split_once(": ").unwrap().1.into(),
            start: start
                .split_once(": ")
                .and_then(|(_, start)| start.parse::<usize>().ok())
                .unwrap()
                - 1,
            length: length
                .split_once(": ")
                .and_then(|(_, start)| start.parse().ok())
                .unwrap(),
        }
    }

    type Output1 = String;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        let mut password = input.seed.clone();

        let mut i = 0;
        while password.len() < input.start + input.length {
            let to_add: String = password[i..=i + i].chars().rev().collect();
            password.push_str(&to_add);

            i += 1;
        }

        password[input.start..input.start + input.length].to_owned()
    }

    type Output2 = String;
    fn part_two(input: &Self::Input) -> Self::Output2 {
        todo!()
    }
}
