use std::str::FromStr;

use aoc_plumbing::Problem;
use rustc_hash::FxHashMap;

#[derive(Debug, Clone)]
pub struct DustyShed {
    part_one: usize,
    part_two: usize,
}

impl FromStr for DustyShed {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut freq = FxHashMap::default();
        for line in s.lines() {
            let id: usize = line.parse()?;
            freq.entry(id).and_modify(|x| *x += 1).or_insert(1_usize);
        }

        let mut sorted: Vec<_> = freq.into_iter().collect();
        sorted.sort_by_key(|x| x.1);

        Ok(Self {
            part_one: sorted.iter().rev().take(3).map(|x| x.0).product(),
            part_two: sorted.iter().take(3).map(|x| x.0).product(),
        })
    }
}

impl Problem for DustyShed {
    const DAY: usize = 1;
    const TITLE: &'static str = "dusty shed";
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
        let solution = DustyShed::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(57062816, 163021374));
    }

    #[test]
    fn example() {
        let input = std::fs::read_to_string("example.txt").expect("Unable to load input");
        let solution = DustyShed::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(186276, 193050));
    }
}
