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
                .unwrap(),
            length: length
                .split_once(": ")
                .and_then(|(_, start)| start.parse().ok())
                .unwrap(),
        }
    }

    type Output1 = String;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        let mut password = input.seed.clone();
        let start = input.start - 1;

        let mut i = 0;
        while password.len() < start + input.length {
            let to_add: String = password[i..=i + i].chars().rev().collect();
            password.push_str(&to_add);

            i += 1;
        }

        password[start..start + input.length].to_owned()
    }

    type Output2 = String;
    fn part_two(input: &Self::Input) -> Self::Output2 {
        let start = input.start + 100000000000000;

        (start..start + input.length)
            .map(|n| {
                let origin = find_origin(n, input.seed.len()) - 1;
                input.seed.chars().nth(origin).unwrap()
            })
            .collect()
    }
}

fn find_origin(pos: usize, seed_len: usize) -> usize {
    if pos <= seed_len {
        return pos;
    }

    let pos = pos - seed_len;
    let len = (0..).find(|&n| triangular_number(n) >= pos).unwrap();

    let start = triangular_number(len - 1);
    let rel_pos = pos - start;

    find_origin(len + (len - rel_pos), seed_len)
}

fn triangular_number(n: usize) -> usize {
    (n.pow(2) + n) / 2
}
