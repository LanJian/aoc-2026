use std::str::FromStr;

use anyhow::bail;
use aoc_plumbing::Problem;

#[derive(Debug, Clone)]
pub struct FulminatingFarmland {
    part_one: usize,
    part_two: usize,
}

impl FromStr for FulminatingFarmland {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut dist = 0;
        let mut a = 0;
        let mut freq = [0; 6];

        for c in s.trim().chars() {
            let b = match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => bail!("unexpected color"),
            };
            freq[b] += 1;

            let diff = if b <= a { b + 6 - a } else { b - a };

            dist += diff;
            a = b;
        }

        let mut rearranged = 0;
        let mut initial = 5;
        for i in (1..6).rev() {
            let count = freq[i];
            if count > 0 {
                rearranged += initial;
                rearranged += (count - 1) * 6;
                initial = 5;
            } else {
                initial -= 1;
            }
        }
        rearranged += freq[0] * 6;

        Ok(Self {
            part_one: dist,
            part_two: rearranged,
        })
    }
}

impl Problem for FulminatingFarmland {
    const DAY: usize = 2;
    const TITLE: &'static str = "fulminating farmland";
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
        let solution = FulminatingFarmland::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(3544, 5683));
    }

    #[test]
    fn example() {
        let input = std::fs::read_to_string("example.txt").expect("Unable to load input");
        let solution = FulminatingFarmland::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(23, 103));
    }
}
