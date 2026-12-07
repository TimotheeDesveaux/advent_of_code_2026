use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

use crate::days::Day;

pub struct Day06;

type Grid = HashMap<u32, HashSet<u32>>;

fn distances_from(root: u32, grid: &Grid) -> HashMap<u32, u32> {
    let mut distances = HashMap::from([(root, 0)]);

    let mut queue = VecDeque::from([root]);
    while let Some(curr) = queue.pop_front() {
        for adj in grid[&curr].iter() {
            if !distances.contains_key(&adj) {
                distances.insert(*adj, distances[&curr] + 1);
                queue.push_back(*adj);
            }
        }
    }

    distances
}

impl Day for Day06 {
    type Input = Grid;
    fn parse(input_string: &str) -> Self::Input {
        let edges: Vec<_> = input_string
            .lines()
            .map(|l| {
                let (src, dsts) = l.split_once("-").unwrap();
                let src: u32 = src.parse().unwrap();
                let dsts: Vec<u32> = dsts.split(",").map(|dst| dst.parse().unwrap()).collect();

                (src, dsts)
            })
            .collect();

        let mut grid: Grid = HashMap::new();
        for (src, dsts) in edges {
            for dst in dsts {
                grid.entry(src).or_default().insert(dst);
                grid.entry(dst).or_default().insert(src);
            }
        }
        grid
    }

    type Output1 = u32;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        input
            .iter()
            .filter_map(
                |(&light, adj)| {
                    if adj.len() == 2 { Some(light) } else { None }
                },
            )
            .map(|corner| {
                distances_from(corner, &input)
                    .into_iter()
                    .collect::<HashSet<_>>()
            })
            .reduce(|acc, dist| acc.intersection(&dist).cloned().collect()) // Center is equidistant from each corner
            .unwrap()
            .iter()
            .exactly_one()
            .unwrap()
            .0
    }

    type Output2 = u32;
    fn part_two(input: &Self::Input) -> Self::Output2 {
        0
    }
}
