use std::str::FromStr;

use anyhow::anyhow;

use aoc_plumbing::Problem;
use nom::branch::alt;
use nom::character::complete::space1;
use nom::combinator::{all_consuming, map, value};
use nom::multi::separated_list1;
use nom::sequence::{preceded, separated_pair};
use nom::{
    IResult, Parser, bytes::complete::tag, character::complete::char,
    character::complete::u64 as parse_u64, sequence::delimited,
};
use rustc_hash::FxHashSet;

fn parse_op(input: &str) -> IResult<&str, Op> {
    alt((
        map(separated_pair(parse_u64, tag("->"), parse_u64), |(a, b)| {
            Op::Rep(a, b)
        }),
        map(preceded(char('*'), parse_u64), Op::Mul),
        map(preceded(char('/'), parse_u64), Op::Div),
        value(Op::Bks, tag("bksp")),
        value(Op::Oct, tag("oct")),
        map(parse_u64, Op::App),
    ))(input)
}

#[derive(Debug, Clone, Copy)]
enum Op {
    App(u64),
    Mul(u64),
    Div(u64),
    Rep(u64, u64),
    Oct,
    Bks,
}

impl Op {
    fn decimal_to_octal(n: u64) -> u64 {
        let mut ret = 0;
        let mut cur = n;
        let mut place = 1;

        while cur > 0 {
            ret += (cur % 8) * place;
            cur /= 8;
            place *= 10;
        }

        ret
    }

    fn replace(n: u64, a: u64, b: u64) -> u64 {
        if n == 0 && a == 0 {
            return b;
        }

        let mut ret = 0;
        let mut cur = n;
        let mut place = 1;

        while cur > 0 {
            let d = cur % 10;

            if d == a {
                ret += b * place;
            } else {
                ret += d * place;
            }

            cur /= 10;
            place *= 10;
        }

        ret
    }

    fn apply(&self, n: u64) -> u64 {
        match *self {
            Self::App(x) => n * 10 + x,
            Self::Mul(x) => n * x,
            Self::Div(x) => n / x,
            Self::Rep(a, b) => Self::replace(n, a, b),
            Self::Oct => Self::decimal_to_octal(n),
            Self::Bks => n / 10,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RhythmicFactory {
    buttons: Vec<Op>,
    part_one: u64,
    part_two: u64,
}

impl FromStr for RhythmicFactory {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (_, buttons) = all_consuming(separated_list1(
            space1,
            delimited(char('['), parse_op, char(']')),
        ))
        .parse(s.trim())
        .map_err(|_| anyhow!("unexpected op"))?;

        let mut factory = Self {
            buttons,
            part_one: 0,
            part_two: 0,
        };
        factory.process();

        Ok(factory)
    }
}

impl RhythmicFactory {
    fn process(&mut self) {
        let mut cur = FxHashSet::default();
        let mut next = FxHashSet::default();
        let mut all = FxHashSet::default();
        let mut sum = 0;
        cur.insert(0);

        let mut i = 0;

        loop {
            let mut has_new = false;

            if i == 3 {
                self.part_one = sum;
            }

            for x in cur.drain() {
                for op in &self.buttons {
                    let n = op.apply(x);

                    if n > 9999 {
                        continue;
                    }

                    if all.insert(n) {
                        next.insert(n);
                        has_new = true;
                        sum += n;
                    }
                }
            }

            if !has_new {
                break;
            }

            std::mem::swap(&mut cur, &mut next);
            i += 1;
        }

        self.part_two = sum;
    }
}

impl Problem for RhythmicFactory {
    const DAY: usize = 5;
    const TITLE: &'static str = "rhythmic factory";
    const README: &'static str = include_str!("../README.md");

    type ProblemError = anyhow::Error;
    type P1 = u64;
    type P2 = u64;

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
        let solution = RhythmicFactory::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(14845, 42224328));
    }

    #[test]
    fn example() {
        let input = std::fs::read_to_string("example.txt").expect("Unable to load input");
        let solution = RhythmicFactory::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(4268, 35332647));
    }

    #[test]
    fn apply() {
        assert_eq!(Op::App(9).apply(1), 19);
        assert_eq!(Op::Mul(9).apply(2), 18);
        assert_eq!(Op::Div(9).apply(20), 2);
        assert_eq!(Op::Rep(9, 3).apply(9239), 3233);
        assert_eq!(Op::Oct.apply(9), 11);
        assert_eq!(Op::Bks.apply(239), 23);

        assert_eq!(Op::Bks.apply(2), 0);
        assert_eq!(Op::Bks.apply(0), 0);
        assert_eq!(Op::Div(9).apply(2), 0);
        assert_eq!(Op::App(9).apply(0), 9);
        assert_eq!(Op::Rep(0, 8).apply(0), 8);
        assert_eq!(Op::Rep(0, 5).apply(107), 157);
    }
}
