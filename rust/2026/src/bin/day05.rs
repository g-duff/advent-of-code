use std::fs;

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

fn main() {
    let input = fs::read_to_string("./data/day05.input").unwrap();

    let pt1_generate_candidates = part_1(&input);
    println!("Part 1 - generate candidates: {pt1_generate_candidates}");

    let buttons = parse(&input);
    let pt1_recursion: i32 = step_pt1(&buttons, 0, 0).iter().sum();
    println!("Part 1 - recursion: {pt1_recursion}");

    let pt1 = part_1(&input);
    println!("Part 1: {pt1}");

    let buttons = parse(&input);
    let pt2: i32 = solve_pt2(&buttons);
    println!("Part 2: {pt2}");
}

fn part_1(input: &str) -> i32 {
    let buttons = parse(input);

    let len = buttons.len();

    let single_push_candidates = 0..len;
    let double_push_candidates = (0..len).flat_map(|i| (0..len).map(move |j| (i, j)));
    let triple_push_candidates =
        (0..len).flat_map(|i| (0..len).flat_map(move |j| (0..len).map(move |k| (i, j, k))));

    let single_push_values = single_push_candidates
        .map(|i| press(&buttons[i], 0))
        .collect::<HashSet<i32>>();
    let double_push_values = double_push_candidates
        .map(|(i, j)| press(&buttons[i], press(&buttons[j], 0)))
        .collect::<HashSet<i32>>();
    let triple_push_values = triple_push_candidates
        .map(|(i, j, k)| press(&buttons[i], press(&buttons[j], press(&buttons[k], 0))))
        .collect::<HashSet<i32>>();

    let single_double = single_push_values
        .union(&double_push_values)
        .copied()
        .collect::<HashSet<i32>>();

    single_double.union(&triple_push_values).sum()
}

fn solve_pt2(buttons: &[Button]) -> i32 {
    let mut nodes: HashSet<i32> = HashSet::new();
    let mut explored: HashSet<i32> = HashSet::new();
    let mut to_explore: Vec<i32> = vec![0];

    while let Some(prev) = to_explore.pop() {
        for button in buttons {
            let res = press(button, prev);
            explored.insert(prev);
            if res <= 9999 {
                nodes.insert(res);
                if !explored.contains(&res) {
                    to_explore.push(res);
                }
            }
        }
    }

    explored.iter().sum()
}

fn step_pt1(buttons: &[Button], cook_time: i32, presses: i32) -> HashSet<i32> {
    buttons
        .iter()
        .map(|button| {
            let next_cook_time = press(button, cook_time);
            if presses + 1 > 3 {
                return HashSet::from([cook_time]);
            }
            step_pt1(buttons, next_cook_time, presses + 1)
        })
        .fold(HashSet::new(), |acc, s| {
            s.union(&acc).copied().collect::<HashSet<i32>>()
        })
}

fn press(button: &Button, value: i32) -> i32 {
    match button {
        Button::Appender { x } => value * 10 + x,
        Button::Multiply { x } => value * x,
        Button::Divide { x } => {
            if value == 0 {
                0
            } else {
                value / x
            }
        }
        Button::Replace { from, to } => value
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse::<i32>()
            .unwrap(),
        Button::Octal => format!("{value:o}").parse::<i32>().unwrap(),
        Button::Backspace => {
            if value == 0 {
                0
            } else {
                value / 10
            }
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|b| {
            if b == "[bksp]" {
                Button::Backspace
            } else if b == "[oct]" {
                Button::Octal
            } else if b.contains("->") {
                let numstr = b.replace("[", "").replace("]", "");
                let nums = numstr.split("->").collect::<Vec<_>>();
                let from = nums[0].parse::<i32>().unwrap();
                let to = nums[1].parse::<i32>().unwrap();
                Button::Replace { from, to }
            } else if b.contains("/") {
                let numstr = b.replace("[", "").replace("]", "").replace("/", "");
                let x = numstr.parse::<i32>().unwrap();
                Button::Divide { x }
            } else if b.contains("*") {
                let numstr = b.replace("[", "").replace("]", "").replace("*", "");
                let x = numstr.parse::<i32>().unwrap();
                Button::Multiply { x }
            } else {
                let numstr = b.replace("[", "").replace("]", "");
                let x = numstr.parse::<i32>().unwrap();
                Button::Appender { x }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn parsing() {
        // Given
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        // When
        let parsed = parse(input);

        // Then
        assert_eq!(parsed[0], Button::Appender { x: 9 });
        assert_eq!(parsed[1], Button::Multiply { x: 9 });
        assert_eq!(parsed[2], Button::Divide { x: 2 });
        assert_eq!(parsed[3], Button::Replace { from: 1, to: 9 });
        assert_eq!(parsed[4], Button::Octal);
        assert_eq!(parsed[5], Button::Backspace);
    }

    #[test]
    fn test_part_1() {
        // Given
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        // When
        let pt1 = part_1(input);

        // Then
        assert_eq!(pt1, 4268);
    }

    #[test]
    fn test_part_1_recurse() {
        // Given
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        // When
        let buttons = parse(input);
        let pt1: i32 = step_pt1(&buttons, 0, 0).iter().sum();

        // Then
        assert_eq!(pt1, 4268);
    }

    #[test]
    fn test_part_2() {
        // Given
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        // When
        let buttons = parse(input);
        let ans: i32 = solve_pt2(&buttons);

        // Then
        assert_eq!(ans, 35332647);
    }
}
