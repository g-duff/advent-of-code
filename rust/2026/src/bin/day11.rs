use std::range::RangeInclusive;
use std::{cmp, fs, str};

use anyhow::{Context, Error, Result, anyhow, bail};

use env_logger::Env;
use log::{debug, info};

fn main() -> Result<()> {
    let env = Env::default().filter_or("LOG_LEVEL", "info");
    env_logger::init_from_env(env);

    let input = fs::read_to_string("./data/day11.example").unwrap();
    let instructions: Vec<Instruction> = input
        .lines()
        .map(|line| line.parse())
        .collect::<Result<_>>()?;

    let pt1: i64 = instructions
        .iter()
        .fold(2026, |acc, instruction| instruction.apply(acc));
    info!("Part 1: {pt1}");

    let pt2 = solve_pt2(&instructions);
    info!("Part 2: {pt2}");

    Ok(())
}

fn solve_pt2(instructions: &[Instruction]) -> usize {
    let mut ranges: Vec<RangeInclusive<i64>> = vec![RangeInclusive {
        start: 2026,
        last: 2026,
    }];

    for (count, instruction) in instructions.iter().enumerate().rev() {
        debug!("Instruction: {count}");
        let ranges_with_inverted_applied: Vec<RangeInclusive<i64>> = ranges
            .iter()
            .map(|range| instruction.invert_instruction_on_range(range))
            .collect();
        ranges = match instruction.condition {
            Condition::Pass {} => ranges_with_inverted_applied,
            _ => {
                let ranges_to_keep = ranges_with_inverted_applied
                    .iter()
                    .copied()
                    .filter(|range| {
                        instruction.condition.predicate(&range.start)
                            || instruction.condition.predicate(&range.last)
                    })
                    .map(|range| match instruction.condition {
                        Condition::GreaterThan { x } => {
                            if range.contains(&x) {
                                RangeInclusive {
                                    start: x + 1,
                                    last: range.last,
                                }
                            } else {
                                range
                            }
                        }
                        Condition::LessThan { x } => {
                            if range.contains(&x) {
                                RangeInclusive {
                                    start: range.start,
                                    last: x - 1,
                                }
                            } else {
                                range
                            }
                        }
                        _ => panic!("Unreachable"),
                    });

                let ranges_from_before = ranges
                    .iter()
                    .copied()
                    .filter(|range| {
                        !instruction.condition.predicate(&range.start)
                            || !instruction.condition.predicate(&range.last)
                    })
                    .map(|range| match instruction.condition {
                        Condition::GreaterThan { x } => {
                            if range.contains(&x) {
                                RangeInclusive {
                                    start: range.start,
                                    last: x,
                                }
                            } else {
                                range
                            }
                        }
                        Condition::LessThan { x } => {
                            if range.contains(&x) {
                                RangeInclusive {
                                    start: x,
                                    last: range.last,
                                }
                            } else {
                                range
                            }
                        }
                        _ => panic!("Unreachable"),
                    });

                let unmerged_ranges: Vec<_> = ranges_from_before.chain(ranges_to_keep).collect();
                merge_ranges(unmerged_ranges)
            }
        };
    }
    ranges.iter().map(|r| (r.last - r.start + 1) as usize).sum()
}

fn merge_ranges(mut unmerged_ranges: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
    unmerged_ranges.sort_by_key(|r| r.start);
    let mut umi = unmerged_ranges.iter();
    let mut new_ranges: Vec<RangeInclusive<i64>> = vec![*umi.next().unwrap()];

    for &r in umi {
        let mut nr = new_ranges.pop().unwrap();
        if nr.last + 1 >= r.start {
            nr.last = r.last;
            new_ranges.push(nr);
        } else {
            new_ranges.push(nr);
            new_ranges.push(r);
        }
    }

    new_ranges
}

//
// Strucs
//
#[derive(PartialEq, Debug)]
struct Instruction {
    condition: Condition,
    coefficient: i64,
    offset: i64,
}

#[derive(PartialEq, Debug)]
enum Condition {
    GreaterThan { x: i64 },
    LessThan { x: i64 },
    Pass {},
}

impl Instruction {
    fn apply(&self, a: i64) -> i64 {
        if self.condition.predicate(&a) {
            a * self.coefficient + self.offset
        } else {
            a
        }
    }

    fn invert(&self, a: i64) -> i64 {
        (a - self.offset) * self.coefficient
    }

    fn invert_instruction_on_range(
        &self,
        RangeInclusive { start, last }: &RangeInclusive<i64>,
    ) -> RangeInclusive<i64> {
        let next_marker_a = self.invert(*start);
        let next_marker_b = self.invert(*last);
        let next_start = cmp::min(next_marker_a, next_marker_b);
        let next_last = cmp::max(next_marker_a, next_marker_b);

        RangeInclusive {
            start: next_start,
            last: next_last,
        }
    }
}

impl Condition {
    fn predicate(&self, a: &i64) -> bool {
        match self {
            Condition::GreaterThan { x } => a > x,
            Condition::LessThan { x } => a < x,
            Condition::Pass {} => true,
        }
    }
}

impl str::FromStr for Condition {
    type Err = Error;
    fn from_str(input: &str) -> Result<Condition> {
        // Assume acc is on lhs
        let greater_than = input.split_once(" > ");
        let less_than = input.split_once(" < ");
        match (greater_than, less_than) {
            (Some((_, rhs)), None) => Ok(Condition::GreaterThan { x: rhs.parse()? }),
            (None, Some((_, rhs))) => Ok(Condition::LessThan { x: rhs.parse()? }),
            _ => bail!("Condition failed to parse"),
        }
    }
}

impl str::FromStr for Instruction {
    type Err = Error;
    fn from_str(input: &str) -> Result<Instruction> {
        let (_, inst) = input
            .split_once(" = ")
            .ok_or(anyhow!("Failed split on ="))?;

        let (insts, condition): (&str, Condition) = match inst.split_once(" if ") {
            Some((lhs, rhs)) => (lhs, rhs.parse()?),
            None => (inst, Condition::Pass {}),
        };

        let add = insts.split_once(" + ");
        let subtract = insts.split_once(" - ");

        match (add, subtract) {
            (Some((lhs, rhs)), None) => match (lhs, rhs) {
                ("acc", x) => Ok(Instruction {
                    coefficient: 1,
                    offset: x.parse().context("Parsing add rhs failed")?,
                    condition,
                }),
                (x, "acc") => Ok(Instruction {
                    coefficient: 1,
                    offset: x.parse().context("Parsing add lhs failed")?,
                    condition,
                }),
                _ => bail!("No 'acc' found"),
            },
            (None, Some((lhs, rhs))) => match (lhs, rhs) {
                ("acc", x) => Ok(Instruction {
                    coefficient: 1,
                    offset: x.parse().context("Parsing subtract rhs failed")?,
                    condition,
                }),
                (x, "acc") => Ok(Instruction {
                    coefficient: -1,
                    offset: x.parse().context("Parsing subtract rhs failed")?,
                    condition,
                }),
                _ => bail!("No 'acc' found"),
            },
            _ => bail!("Cannot be both add and subtract"),
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    const INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_parsing() -> Result<()> {
        let instructions: Vec<Instruction> = INPUT
            .lines()
            .map(|line| line.parse())
            .collect::<Result<_>>()?;

        assert_eq!(
            instructions[0],
            Instruction {
                coefficient: 1,
                offset: 48,
                condition: Condition::LessThan { x: 460 }
            }
        );
        assert_eq!(
            instructions[1],
            Instruction {
                coefficient: -1,
                offset: 1538,
                condition: Condition::Pass {}
            }
        );
        assert_eq!(
            instructions[2],
            Instruction {
                coefficient: -1,
                offset: 2109,
                condition: Condition::GreaterThan { x: 1055 }
            }
        );
        Ok(())
    }

    #[test]
    fn test_pt1() -> Result<()> {
        // Given
        let instructions: Vec<Instruction> = INPUT
            .lines()
            .map(|line| line.parse())
            .collect::<Result<_>>()?;

        // When
        let res: i64 = instructions
            .iter()
            .fold(2026, |acc, instruction| instruction.apply(acc));

        assert_eq!(res, 3545);
        Ok(())
    }

    #[test]
    fn test_pt2() -> Result<()> {
        // Given
        let instructions: Vec<Instruction> = INPUT
            .lines()
            .map(|line| line.parse())
            .collect::<Result<_>>()?;

        // When
        let res = solve_pt2(&instructions);

        assert_eq!(res, 40);
        Ok(())
    }
}
