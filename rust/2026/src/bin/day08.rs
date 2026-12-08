use std::{fs, str};

use anyhow::{Error, Result, bail};
use env_logger::Env;
use log::{debug, info};

#[derive(PartialEq, Debug)]
struct PasswordParameters {
    seed: String,
    start: usize,
    length: usize,
}

fn main() -> Result<()> {
    let env = Env::default().filter_or("LOG_LEVEL", "trace");
    env_logger::init_from_env(env);

    let input = fs::read_to_string("./data/day08.input").unwrap();
    let parsed: PasswordParameters = input.parse()?;
    info!("{parsed:?}");

    let pt1 = solve_pt1(&parsed);
    info!("{pt1}");

    Ok(())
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

        debug!("New chars: {additional_chars}");
        debug!("{generated}")
    }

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
}
