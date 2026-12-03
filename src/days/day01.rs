use std::collections::HashMap;

use crate::days::Day;

pub struct Day01;

impl Day for Day01 {
    type Input = Vec<(u32, u32)>;
    fn parse(input: &str) -> Self::Input {
        let mut freq: Vec<(u32, u32)> = input
            .lines()
            .map(|s| s.parse().unwrap())
            .fold(HashMap::new(), |mut acc, n| {
                *acc.entry(n).or_default() += 1;
                acc
            })
            .into_iter()
            .collect();

        freq.sort_unstable_by_key(|&(_, count)| count);
        freq
    }

    type Output1 = u32;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        input.iter().rev().take(3).map(|(id, _)| id).product()
    }

    type Output2 = u32;
    fn part_two(input: &Self::Input) -> u32 {
        input.iter().take(3).map(|(id, _)| id).product()
    }
}
