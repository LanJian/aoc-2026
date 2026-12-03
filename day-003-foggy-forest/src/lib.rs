use std::str::FromStr;

use aoc_common::grid::{Coordinate, Grid};
use aoc_plumbing::Problem;
use rayon::iter::IntoParallelIterator;
use rayon::iter::ParallelIterator;

#[derive(Debug, Clone)]
pub struct FoggyForest {
    grid: Grid<char>,
    trees: Vec<Coordinate>,
    part_one: usize,
    part_two: usize,
}

impl FromStr for FoggyForest {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut grid_data = Vec::default();
        let mut trees = Vec::default();

        for (i, line) in s.trim().lines().enumerate() {
            let mut row_data = Vec::default();

            for (j, c) in line.trim().chars().enumerate() {
                let coord = (i, j).into();

                if c == '#' {
                    trees.push(coord);
                }

                row_data.push(c);
            }

            grid_data.push(row_data);
        }

        let mut forest = Self {
            grid: grid_data.into(),
            trees,
            part_one: 0,
            part_two: 0,
        };

        forest.process();

        Ok(forest)
    }
}

impl FoggyForest {
    fn process(&mut self) {
        let r = (0..self.trees.len() - 1)
            .into_par_iter()
            .map(|i| {
                let a = self.trees[i];

                let mut aligned = 0_usize;
                let mut rotated = 0_usize;

                for j in (i + 1)..self.trees.len() {
                    let b = self.trees[j];

                    let dr = b.row() - a.row();
                    let dc = b.col() - a.col();

                    let c = (b.row() + dc, b.col() - dr).into();
                    let d = (a.row() + dc, a.col() - dr).into();
                    if let (Some(cc), Some(dd)) = (self.grid.get(c), self.grid.get(d))
                        && (cc, dd) == ('#', '#')
                    {
                        rotated += 1;

                        if dr == 0 || dc == 0 {
                            aligned += 1;
                        }
                    }

                    let e = (b.row() - dc, b.col() + dr).into();
                    let f = (a.row() - dc, a.col() + dr).into();
                    if let (Some(ee), Some(ff)) = (self.grid.get(e), self.grid.get(f))
                        && (ee, ff) == ('#', '#')
                    {
                        rotated += 1;

                        if dr == 0 || dc == 0 {
                            aligned += 1;
                        }
                    }
                }

                (aligned, rotated)
            })
            .reduce(|| (0, 0), |a, b| (a.0 + b.0, a.1 + b.1));

        self.part_one = r.0 / 4;
        self.part_two = r.1 / 4;
    }
}

impl Problem for FoggyForest {
    const DAY: usize = 3;
    const TITLE: &'static str = "foggy forest";
    const README: &'static str = include_str!("../README.md");

    type ProblemError = anyhow::Error;
    type P1 = usize;
    type P2 = usize;

    fn part_one(&mut self) -> Result<Self::P1, Self::ProblemError> {
        Ok(self.part_one)
    }

    fn part_two(&mut self) -> Result<Self::P2, Self::ProblemError> {
        Ok(self.part_two)
    }
}

#[cfg(test)]
mod tests {
    use aoc_plumbing::Solution;

    use super::*;

    #[test]
    #[ignore]
    fn full_dataset() {
        let input = std::fs::read_to_string("input.txt").expect("Unable to load input");
        let solution = FoggyForest::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(264, 941));
    }

    #[test]
    fn example() {
        let input = std::fs::read_to_string("example.txt").expect("Unable to load input");
        let solution = FoggyForest::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(91, 196));
    }
}
