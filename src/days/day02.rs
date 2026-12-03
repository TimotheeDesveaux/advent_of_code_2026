use crate::days::Day;

#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

pub struct Day02;

fn compute_distance(input: &Vec<Waypoint>) -> u32 {
    input
        .iter()
        .fold((Waypoint::Red, 0), |mut acc, waypoint| {
            let src = acc.0 as u32;
            let dst = *waypoint as u32;

            acc.1 += if dst > src {
                dst - src
            } else {
                (dst + 6) - src
            };

            acc.0 = *waypoint;
            acc
        })
        .1
}

impl Day for Day02 {
    type Input = Vec<Waypoint>;
    fn parse(input: &str) -> Self::Input {
        input
            .trim()
            .chars()
            .map(|c| match c {
                'r' => Waypoint::Red,
                'o' => Waypoint::Orange,
                'y' => Waypoint::Yellow,
                'g' => Waypoint::Green,
                'b' => Waypoint::Blue,
                'v' => Waypoint::Violet,
                _ => unreachable!(),
            })
            .collect()
    }

    type Output1 = u32;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        compute_distance(input)
    }

    type Output2 = u32;
    fn part_two(input: &Self::Input) -> Self::Output2 {
        let ord_discriminant = |w: Waypoint| match w {
            Waypoint::Red => 0,
            Waypoint::Orange => 5,
            Waypoint::Yellow => 4,
            Waypoint::Green => 3,
            Waypoint::Blue => 2,
            Waypoint::Violet => 1,
        };

        let mut input = input.clone();
        input.sort_by(|a, b| ord_discriminant(*a).cmp(&ord_discriminant(*b)));

        compute_distance(&input)
    }
}
