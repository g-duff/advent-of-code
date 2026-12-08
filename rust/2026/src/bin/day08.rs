use std::{fs, iter, str};

use anyhow::{Error, Result, bail};
use env_logger::Env;
use log::{debug, info, trace};

#[derive(PartialEq, Debug)]
struct PasswordParameters {
    seed: String,
    start: usize,
    length: usize,
}

fn main() -> Result<()> {
    let env = Env::default().filter_or("LOG_LEVEL", "info");
    env_logger::init_from_env(env);

    let input = fs::read_to_string("./data/day08.input").unwrap();
    let parsed: PasswordParameters = input.parse()?;
    debug!("{parsed:?}");

    let pt1 = solve_pt1(&parsed);
    info!("Part 1: {pt1}");

    let part2_parameters = PasswordParameters {
        seed: parsed.seed,
        length: parsed.length,
        start: parsed.start + 100000000000000,
    };
    let pt2 = solve_pt2(&part2_parameters);
    info!("Part 2: {pt2}");
    Ok(())
}

fn solve_pt2(
    PasswordParameters {
        seed,
        start,
        length,
    }: &PasswordParameters,
) -> String {
    let seed_length = seed.len();
    (*start..(start + length))
        .map(|idx| {
            let ans_idx = iter::successors(Some(idx), |&i| {
                (i > seed_length).then(|| get_parent_idx(seed_length, i))
            })
            .last()
            .unwrap();
            debug!("ans_idx: {ans_idx}");

            let ans_char = seed.chars().nth(ans_idx - 1).unwrap();
            debug!("answer_character: {ans_char}");
            ans_char
        })
        .collect::<String>()
}

fn get_parent_idx(seed_length: usize, child_idx: usize) -> usize {
    let (step_count, upper_len) = get_step_count(seed_length, child_idx);
    let delta = upper_len - child_idx;
    let parent_idx = step_count + delta;
    trace!("idx: {parent_idx}, upper_len: {upper_len}, step_count: {step_count}, delta: {delta}");
    parent_idx
}

fn get_step_count(seed_length: usize, idx: usize) -> (usize, usize) {
    let arithmetic_sequence_sum = idx - seed_length;
    let quotient = (1 + 8 * arithmetic_sequence_sum).isqrt();

    let trial_count = (quotient - 1) / 2;
    let trial_offset = seed_length + trial_count * (trial_count + 1) / 2;

    if trial_offset >= idx {
        (trial_count, trial_offset)
    } else {
        let count = trial_count + 1;
        let offset = seed_length + count * (count + 1) / 2;
        (count, offset)
    }
}

fn solve_pt1(
    PasswordParameters {
        seed,
        start,
        length,
    }: &PasswordParameters,
) -> String {
    let total_str_length = start + length + 1;

    let mut generated: String = seed.clone();

    let mut counter = 0;
    while generated.len() < total_str_length {
        let additional_chars = String::from(
            &generated[counter..(1 + counter * 2)]
                .chars()
                .rev()
                .collect::<String>(),
        );
        generated.push_str(&additional_chars);
        counter += 1;

        trace!("New chars: {additional_chars}");
        trace!("{generated}")
    }

    debug!("Counter from part 1: {counter}");
    let ploc = (start - 1)..(start + length - 1);
    String::from(&generated[ploc])
}

impl str::FromStr for PasswordParameters {
    type Err = Error;

    fn from_str(input: &str) -> Result<PasswordParameters> {
        let seed = match input.lines().find(|line| line.starts_with("Seed: ")) {
            Some(s) => s.trim_prefix("Seed: ").to_string(),
            None => bail!("Did not find Seed"),
        };

        let start = match input
            .lines()
            .find(|line| line.starts_with("Password start: "))
        {
            Some(s) => s.trim_prefix("Password start: ").parse::<usize>()?,
            None => bail!("Did not find Start"),
        };

        let length = match input
            .lines()
            .find(|line| line.starts_with("Password length: "))
        {
            Some(s) => s.trim_prefix("Password length: ").parse::<usize>()?,
            None => bail!("Did not find Length"),
        };

        Ok(PasswordParameters {
            seed,
            start,
            length,
        })
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_parse() -> Result<()> {
        // Given
        let input = "Seed: abcde
Password start: 60
Password length: 8";

        // When
        let result: PasswordParameters = input.parse()?;

        assert_eq!(
            result,
            PasswordParameters {
                seed: String::from("abcde"),
                start: 60,
                length: 8,
            }
        );
        Ok(())
    }

    #[test]
    fn test_solve_pt1() {
        // Given
        let params = PasswordParameters {
            seed: String::from("abcde"),
            start: 60,
            length: 8,
        };

        // When
        let ans: String = solve_pt1(&params);
        assert_eq!(ans, "dceacbed");
    }

    #[test]
    fn test_comparison_10() {
        // Given
        let params = PasswordParameters {
            seed: String::from("abcde"),
            start: 10,
            length: 10,
        };

        // When/Then
        assert_eq!(solve_pt1(&params), solve_pt2(&params))
    }

    #[test]
    fn test_comparison_50() {
        // Given
        let params = PasswordParameters {
            seed: String::from("fghij"),
            start: 50,
            length: 10,
        };

        // When/Then
        assert_eq!(solve_pt1(&params), solve_pt2(&params))
    }

    #[test]
    fn test_comparison_100() {
        // Given
        let params = PasswordParameters {
            seed: String::from("zyxwv"),
            start: 100,
            length: 10,
        };

        // When/Then
        assert_eq!(solve_pt1(&params), solve_pt2(&params))
    }

    #[test]
    fn test_solve_pt2_small_number() {
        // Given
        let params = PasswordParameters {
            seed: String::from("abcde"),
            start: 60,
            length: 8,
        };

        // When
        let ans: String = solve_pt2(&params);
        assert_eq!(ans, "dceacbed");
    }

    #[test]
    fn test_solve_pt2_large_number() {
        // Given
        let params = PasswordParameters {
            seed: String::from("abcde"),
            start: 100000000000060,
            length: 8,
        };

        // When
        let ans: String = solve_pt2(&params);
        assert_eq!(ans, "edebcaac");
    }
}
