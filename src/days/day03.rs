use std::collections::HashSet;

use crate::days::Day;

pub struct Day03;

impl Day for Day03 {
    type Input = HashSet<(usize, usize)>;
    fn parse(input_string: &str) -> Self::Input {
        input_string
            .lines()
            .enumerate()
            .flat_map(|(i, line)| {
                line.chars().enumerate().filter_map(move |(j, c)| match c {
                    '#' => Some((i, j)),
                    _ => None,
                })
            })
            .collect()
    }

    type Output1 = u32;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        input.iter().fold(0, |acc, (x1, y1)| {
            acc + input
                .iter()
                .filter(|(x2, y2)| {
                    if x1 == x2 && y1 < y2 {
                        let dist = y2 - y1;
                        input.contains(&(x1 + dist, *y1)) && input.contains(&(x1 + dist, y1 + dist))
                    } else {
                        false
                    }
                })
                .count() as u32
        })
    }

    type Output2 = u32;
    fn part_two(input: &Self::Input) -> Self::Output2 {
        input.iter().fold(0, |acc, (x1, y1)| {
            acc + input
                .iter()
                .filter(|(x2, y2)| {
                    if x1 <= x2 && y1 < y2 {
                        let dist_x = x2 - x1;
                        let dist_y = y2 - y1;

                        if dist_x > *y1 || dist_x > *y2 {
                            return false;
                        }

                        input.contains(&(x1 + dist_y, y1 - dist_x))
                            && input.contains(&(x2 + dist_y, y2 - dist_x))
                    } else {
                        false
                    }
                })
                .count() as u32
        })
    }
}
