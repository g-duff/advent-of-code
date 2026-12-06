use std::{fs, num, str};

use std::collections::HashSet;

#[derive(PartialEq, Debug)]
enum Button {
    Appender { x: i32 },
    Multiply { x: i32 },
    Divide { x: i32 },
    Replace { from: i32, to: i32 },
    Octal,
    Backspace,
}

fn main() -> Result<(), ParseButtonError> {
    let input = fs::read_to_string("./data/day05.input").unwrap();

    let buttons = parse(&input)?;

    let pt1 = solve_pt1(&buttons);
    println!("Part 1 {pt1}");

    let pt2: i32 = solve_pt2(&buttons);
    println!("Part 2: {pt2}");
    Ok(())
}

fn solve_pt1(buttons: &[Button]) -> i32 {
    (0..3)
        .fold(HashSet::from([0]), |last_frontier, _step| {
            expand_reached(buttons, &last_frontier)
        })
        .iter()
        .sum()
}

fn expand_reached(buttons: &[Button], last_frontier: &HashSet<i32>) -> HashSet<i32> {
    last_frontier
        .iter()
        .copied()
        .flat_map(|val| press_all(buttons, val))
        .chain(last_frontier.clone())
        .collect::<HashSet<i32>>()
}

fn solve_pt2(buttons: &[Button]) -> i32 {
    let mut explored: HashSet<i32> = HashSet::from([0]);
    let mut to_explore: Vec<i32> = vec![0];

    while let Some(prev) = to_explore.pop() {
        press_all(buttons, prev).for_each(|res| {
            if res <= 9999 && explored.insert(res) {
                to_explore.push(res);
            }
        })
    }
    explored.iter().sum()
}

fn press_all(buttons: &[Button], value: i32) -> impl Iterator<Item = i32> {
    buttons.iter().map(move |b| press(b, value))
}

fn press(button: &Button, value: i32) -> i32 {
    match button {
        Button::Appender { x } => value * 10 + x,
        Button::Multiply { x } => value * x,
        Button::Divide { x } => {
            if value.is_positive() {
                value / x
            } else {
                0
            }
        }
        Button::Replace { from, to } => value
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse::<i32>()
            .unwrap(),
        Button::Octal => format!("{value:o}").parse::<i32>().unwrap(),
        Button::Backspace => {
            if value.is_positive() {
                value / 10
            } else {
                0
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ParseButtonError;

impl From<num::ParseIntError> for ParseButtonError {
    fn from(_err: num::ParseIntError) -> ParseButtonError {
        ParseButtonError
    }
}

impl str::FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(input: &str) -> Result<Button, ParseButtonError> {
        let button_inner = input
            .strip_prefix('[')
            .ok_or(ParseButtonError)?
            .strip_suffix(']')
            .ok_or(ParseButtonError)?;

        if button_inner == "bksp" {
            Ok(Button::Backspace)
        } else if button_inner == "oct" {
            Ok(Button::Octal)
        } else if let Some((fromstr, tostr)) = button_inner.split_once("->") {
            let from = fromstr.parse::<i32>()?;
            let to = tostr.parse::<i32>()?;
            Ok(Button::Replace { from, to })
        } else if let Some(numstr) = button_inner.strip_prefix("/") {
            let x = numstr.parse::<i32>()?;
            Ok(Button::Divide { x })
        } else if let Some(numstr) = button_inner.strip_prefix("*") {
            let x = numstr.parse::<i32>()?;
            Ok(Button::Multiply { x })
        } else {
            let x = button_inner.parse::<i32>()?;
            Ok(Button::Appender { x })
        }
    }
}

fn parse(input: &str) -> Result<Vec<Button>, ParseButtonError> {
    input
        .split_whitespace()
        .map(|b| b.parse::<Button>())
        .collect::<Result<Vec<_>, _>>()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn parsing() -> Result<(), ParseButtonError> {
        // Given
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        // When
        let parsed = parse(input)?;

        // Then
        assert_eq!(parsed[0], Button::Appender { x: 9 });
        assert_eq!(parsed[1], Button::Multiply { x: 9 });
        assert_eq!(parsed[2], Button::Divide { x: 2 });
        assert_eq!(parsed[3], Button::Replace { from: 1, to: 9 });
        assert_eq!(parsed[4], Button::Octal);
        assert_eq!(parsed[5], Button::Backspace);
        Ok(())
    }

    #[test]
    fn test_part_1() {
        // Given
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        // When
        let buttons = parse(input).unwrap();
        let pt1 = solve_pt1(&buttons);

        // Then
        assert_eq!(pt1, 4268);
    }

    #[test]
    fn test_part_1_nines() -> Result<(), ParseButtonError> {
        // Given
        let input = "[9] [9] [9]";

        // When
        let buttons = parse(input)?;
        let pt1 = solve_pt1(&buttons);

        // Then
        assert_eq!(pt1, 1107);
        Ok(())
    }

    #[test]
    fn test_part_1_recurse() -> Result<(), ParseButtonError> {
        // Given
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        // When
        let buttons = parse(input)?;
        let pt1: i32 = step_pt1(&buttons, 0, 0).iter().sum();

        // Then
        assert_eq!(pt1, 4268);
        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<(), ParseButtonError> {
        // Given
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        // When
        let buttons = parse(input)?;
        let ans: i32 = solve_pt2(&buttons);

        // Then
        assert_eq!(ans, 35332647);
        Ok(())
    }

    fn step_pt1(buttons: &[Button], cook_time: i32, presses: i32) -> HashSet<i32> {
        press_all(buttons, cook_time)
            .map(|next_cook_time| {
                if presses + 1 > 3 {
                    return HashSet::from([cook_time]);
                }
                step_pt1(buttons, next_cook_time, presses + 1)
            })
            .fold(HashSet::new(), |acc, s| {
                s.union(&acc).copied().collect::<HashSet<i32>>()
            })
    }
}
