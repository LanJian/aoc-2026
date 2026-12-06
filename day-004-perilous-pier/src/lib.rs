use std::str::FromStr;

use aoc_plumbing::Problem;

#[derive(Debug, Clone)]
pub struct PerilousPier {
    part_one: usize,
    part_two: usize,
}

impl FromStr for PerilousPier {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (part_one, part_two) = rayon::join(
            || {
                s.trim()
                    .lines()
                    .map(|x| PerilousPier::process(x.trim()))
                    .sum()
            },
            || PerilousPier::process(s.replace("\n", "").as_str()),
        );

        Ok(Self { part_one, part_two })
    }
}

impl PerilousPier {
    fn process(s: &str) -> usize {
        let chars = s.as_bytes();
        let n = chars.len();

        'outer: for l in 1..=n {
            let mut base = chars[0..l].to_vec();

            for i in (l..n).step_by(l) {
                let candidate = &chars[i..((i + l).min(n))];

                if !PerilousPier::refine(&mut base, candidate) {
                    continue 'outer;
                }
            }

            return l;
        }

        n
    }

    fn refine(base: &mut [u8], candidate: &[u8]) -> bool {
        for i in 0..candidate.len() {
            let (a, b) = (base[i], candidate[i]);
            if a == b'?' && b != b'?' {
                base[i] = b;
            }

            if a != b'?' && b != b'?' && a != b {
                return false;
            }
        }

        true
    }
}

impl Problem for PerilousPier {
    const DAY: usize = 4;
    const TITLE: &'static str = "perilous pier";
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
        let solution = PerilousPier::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(8132, 1642));
    }

    #[test]
    fn example() {
        let input = std::fs::read_to_string("example.txt").expect("Unable to load input");
        let solution = PerilousPier::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(31, 16));
    }
}
