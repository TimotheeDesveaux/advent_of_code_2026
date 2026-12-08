use std::collections::{HashMap, HashSet};

use crate::days::Day;

pub struct Day06;

type Grid = Vec<Vec<u32>>;

impl Day for Day06 {
    type Input = Grid;
    fn parse(input_string: &str) -> Self::Input {
        let edges: Vec<(u32, Vec<u32>)> = input_string
            .lines()
            .map(|l| {
                let (src, dsts) = l.split_once("-").unwrap();
                let src: u32 = src.parse().unwrap();
                let dsts: Vec<u32> = dsts.split(",").map(|dst| dst.parse().unwrap()).collect();

                (src, dsts)
            })
            .collect();

        let mut adj_list: HashMap<u32, Vec<u32>> = HashMap::new();
        for (src, dsts) in edges {
            for dst in dsts {
                adj_list.entry(src).or_default().push(dst);
                adj_list.entry(dst).or_default().push(src);
            }
        }

        let width = adj_list.len().isqrt();
        let mut grid = vec![vec![0; width]; width];
        let mut used = HashSet::new();

        let mut curr = *adj_list.iter().find(|(_, adj)| adj.len() == 2).unwrap().0;
        for i in 0..width {
            used.insert(curr);
            grid[0][i] = curr;

            curr = *adj_list[&curr]
                .iter()
                .find(|&adj| adj_list[adj].len() < 4 && !used.contains(adj))
                .unwrap();
        }

        for i in 1..width {
            for j in 0..width {
                let above = grid[i - 1][j];
                let light = *adj_list[&above]
                    .iter()
                    .find(|&adj| !used.contains(adj))
                    .unwrap();

                used.insert(light);
                grid[i][j] = light;
            }
        }

        grid
    }

    type Output1 = u32;
    fn part_one(input: &Self::Input) -> Self::Output1 {
        let width = input.len();
        input[width / 2][width / 2]
    }

    type Output2 = String;
    fn part_two(input: &Self::Input) -> Self::Output2 {
        const COORD_1: (i32, i32) = (47, 30);
        const COORD_2: (i32, i32) = (29, 59);
        const COORD_3: (i32, i32) = (56, 35);
        const RELATIVE_1_2: (i32, i32) = relative_position(COORD_1, COORD_2);
        const RELATIVE_1_3: (i32, i32) = relative_position(COORD_1, COORD_3);

        let lights: HashMap<_, _> = input
            .iter()
            .enumerate()
            .flat_map(|(i, row)| {
                row.iter()
                    .enumerate()
                    .map(move |(j, &light)| (light, (i as i32, j as i32)))
            })
            .collect();

        let width = input.len() as i32;
        let center = (width / 2, width / 2);

        let mut light_1 = to_cartesian_coordinates(lights[&1], center);
        let mut light_2 = to_cartesian_coordinates(lights[&2], center);
        let mut light_3 = to_cartesian_coordinates(lights[&3], center);
        let mut light_2026 = to_cartesian_coordinates(lights[&2026], center);

        for _ in 0..2 {
            for _ in 0..4 {
                if relative_position(
                    to_grid_coordinates(light_1, center),
                    to_grid_coordinates(light_2, center),
                ) == RELATIVE_1_2
                    && relative_position(
                        to_grid_coordinates(light_1, center),
                        to_grid_coordinates(light_3, center),
                    ) == RELATIVE_1_3
                {
                    let light_1_grid = to_grid_coordinates(light_1, center);
                    let offset = (COORD_1.0 - light_1_grid.0, COORD_1.1 - light_1_grid.1);
                    let light_2026_grid = to_grid_coordinates(light_2026, center);
                    return format!(
                        "{},{}",
                        light_2026_grid.0 + offset.0,
                        light_2026_grid.1 + offset.1
                    );
                }

                light_1 = rotate_90_clockwise(light_1);
                light_2 = rotate_90_clockwise(light_2);
                light_3 = rotate_90_clockwise(light_3);
                light_2026 = rotate_90_clockwise(light_2026);
            }

            light_1 = transpose_x(light_1);
            light_2 = transpose_x(light_2);
            light_3 = transpose_x(light_3);
            light_2026 = transpose_x(light_2026);
        }

        unreachable!()
    }
}

const fn relative_position(coord1: (i32, i32), coord2: (i32, i32)) -> (i32, i32) {
    (coord1.0 - coord2.0, coord1.1 - coord2.1)
}

fn to_cartesian_coordinates(grid_coord: (i32, i32), center: (i32, i32)) -> (i32, i32) {
    (center.0 - grid_coord.0, grid_coord.1 - center.1)
}

fn to_grid_coordinates(cartesian_coord: (i32, i32), center: (i32, i32)) -> (i32, i32) {
    (center.0 - cartesian_coord.0, center.1 + cartesian_coord.1)
}

fn rotate_90_clockwise(coord: (i32, i32)) -> (i32, i32) {
    (coord.1, -coord.0)
}

fn transpose_x(coord: (i32, i32)) -> (i32, i32) {
    (-coord.0, coord.1)
}
