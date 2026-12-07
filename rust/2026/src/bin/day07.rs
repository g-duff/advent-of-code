use std::collections::{HashMap, HashSet};
use std::{fs, str};

use anyhow::{Context, Error, Result};
use env_logger::Env;
use log::{debug, info};

#[derive(Clone, PartialEq, Debug)]
struct Target {
    loc: String,
    instruction: Instruction,
}

#[derive(Clone, PartialEq, Debug)]
enum Instruction {
    At {
        at_coords: Coordinates,
    },
    Between {
        loc_a: String,
        loc_b: String,
    },
    From {
        distance: Coordinates,
        source: String,
    },
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Coordinates {
    x: i32,
    y: i32,
}

fn main() -> Result<()> {
    let env = Env::default().filter_or("LOG_LEVEL", "trace");
    env_logger::init_from_env(env);

    let input = fs::read_to_string("./data/day07.input").unwrap();

    let graph: HashMap<String, Instruction> = input
        .lines()
        .map(|line| line.parse::<Target>().unwrap())
        .map(|t| (t.loc, t.instruction))
        .collect();

    let pt1 = find_location(&graph, "SHOVEL")?;
    info!("Part 1: {pt1:?}");

    let targets: Vec<Target> = input
        .lines()
        .map(|line| line.parse::<Target>().unwrap())
        .collect::<Vec<Target>>();

    let facts: HashMap<String, Coordinates> = targets
        .iter()
        .filter_map(|n| match n.instruction {
            Instruction::At { at_coords } => Some((n.loc.clone(), at_coords)),
            _ => None,
        })
        .collect();
    let entailment = part_2_experiment(&targets, facts, 0);

    let unresolved = targets.iter().filter(|&t| match &t.instruction {
        Instruction::At { at_coords: _ } => entailment.contains_key(&t.loc),
        Instruction::Between { loc_a, loc_b } => {
            entailment.contains_key(&t.loc)
                && entailment.contains_key(loc_a)
                && entailment.contains_key(loc_b)
        }
        Instruction::From {
            source,
            distance: _,
        } => entailment.contains_key(source) && entailment.contains_key(&t.loc),
    });

    for u in unresolved {
        info!("Unresolved: {u:?}");
    }

    let z3_program = format_z3_program(&targets);
    println!("{z3_program}");

    Ok(())
}

fn format_z3_program(targets: &[Target]) -> String {
    let imports = String::from("from z3 import And, Int, Solver, sat");

    let variables_vals: HashSet<String> = targets
        .iter()
        .flat_map(|t| {
            let var_name = t.loc.clone();
            match &t.instruction {
                Instruction::At { at_coords: _ } => vec![var_name],
                Instruction::Between { loc_a, loc_b } => {
                    vec![var_name, loc_a.clone(), loc_b.clone()]
                }
                Instruction::From {
                    source,
                    distance: _,
                } => vec![var_name.clone(), source.clone()],
            }
        })
        .collect();

    let variables: String = variables_vals
        .iter()
        .flat_map(|var| {
            [
                format!("{var}_x = Int(\"{var}_x\")"),
                format!("{var}_y = Int(\"{var}_y\")"),
            ]
        })
        .collect::<Vec<_>>()
        .join("\n");

    let solver = String::from("s = Solver()");

    let statements = targets
        .iter()
        .flat_map(|t| {
            let var_name = t.loc.clone();
            match &t.instruction {
                Instruction::At {
                    at_coords: Coordinates { x, y },
                } => vec![
                    format!("{var_name}_x == {x}"),
                    format!("{var_name}_y == {y}"),
                ],
                Instruction::Between { loc_a, loc_b } => vec![
                    format!("2*{var_name}_x == {loc_a}_x + {loc_b}_x"),
                    format!("2*{var_name}_y == {loc_a}_y + {loc_b}_y"),
                ],
                Instruction::From {
                    source,
                    distance: Coordinates { x, y },
                } => vec![
                    format!("{var_name}_x == {source}_x + {x}"),
                    format!("{var_name}_y == {source}_y + {y}"),
                ],
            }
        })
        .map(|line| format!("s.add({line})"))
        .collect::<Vec<_>>()
        .join("\n");

    let outputs = [
        "assert s.check() == sat",
        "model = s.model()",
        "print(model[SHOVEL_x], model[SHOVEL_y])",
        "print(model[X_x], model[X_y])",
    ]
    .join("\n");

    [imports, variables, solver, statements, outputs].join("\n")
}

fn part_2_experiment(
    targets: &[Target],
    mut facts: HashMap<String, Coordinates>,
    depth: usize,
) -> HashMap<String, Coordinates> {
    if depth > 200 {
        debug!("Targets: {targets:?}");
        return facts;
    }

    let facts_count = facts.len();
    info!("Facts count: {facts_count}");

    let more_facts: HashMap<String, Coordinates> = targets
        .iter()
        .filter_map(|n| match &n.instruction {
            Instruction::At { at_coords: _ } => None,
            Instruction::Between { loc_a, loc_b } => {
                // None
                let a = facts.get(loc_a);
                let b = facts.get(loc_b);

                // Calculate midpoint
                if let (Some(aa), Some(bb)) = (a, b) {
                    let x = aa.x + (bb.x - aa.x) / 2;
                    let y = aa.y + (bb.y - aa.y) / 2;
                    Some((n.loc.to_string(), Coordinates { x, y }))
                } else {
                    // Try to get the midpoint
                    let midd = facts.get(&n.loc);

                    if let (Some(aa), Some(mid)) = (a, midd) {
                        let x = 2 * mid.x - aa.x;
                        let y = 2 * mid.y - aa.y;
                        Some((loc_b.to_string(), Coordinates { x, y }))
                    } else {
                        if let (Some(bb), Some(mid)) = (b, midd) {
                            let x = 2 * mid.x - bb.x;
                            let y = 2 * mid.y - bb.y;
                            Some((loc_a.to_string(), Coordinates { x, y }))
                        } else {
                            None
                        }
                    }
                }
            }
            Instruction::From { distance, source } => {
                // None
                let maybe_source_loc = facts.get(source);
                match maybe_source_loc {
                    Some(source_loc) => {
                        let x = source_loc.x + (distance.x);
                        let y = source_loc.y + (distance.y);
                        Some((n.loc.to_string(), Coordinates { x, y }))
                    }
                    None => {
                        let maybe_target_loc = facts.get(&n.loc);
                        match maybe_target_loc {
                            Some(target_loc) => {
                                let x = target_loc.x - (distance.x);
                                let y = target_loc.y - (distance.y);
                                Some((source.to_string(), Coordinates { x, y }))
                            }
                            None => None,
                        }
                    }
                }
            }
        })
        .collect::<HashMap<String, Coordinates>>();

    let next_n = more_facts.len();
    info!("More facts count: {next_n}");

    for (k, v) in more_facts.iter() {
        let maybe_known_coords = facts.get(k);
        match maybe_known_coords {
            Some(known_coords) => {
                assert_eq!(v, known_coords);
            }
            None => {
                facts.insert(k.to_string(), *v);
            }
        };
    }

    let x_marks_spot = facts.get("X");
    info!("X: {x_marks_spot:?}");
    part_2_experiment(targets, facts, depth + 1)
}

fn find_location(graph: &HashMap<String, Instruction>, target: &str) -> Result<Coordinates> {
    let next_instruction = graph.get(target).context("Target not found")?;

    match next_instruction {
        Instruction::At { at_coords } => {
            debug!("{target} at {at_coords:?}");
            Ok(Coordinates {
                x: at_coords.x,
                y: at_coords.y,
            })
        }
        Instruction::Between { loc_a, loc_b } => {
            debug!("{target} between {loc_a} and {loc_b}. Searching {loc_a}...");
            let coords_a = find_location(graph, loc_a)?;

            debug!("{target} between {loc_a} and {loc_b}. Searching {loc_b}...");
            let coords_b = find_location(graph, loc_b)?;

            let x = coords_a.x + (coords_b.x - coords_a.x) / 2;
            let y = coords_a.y + (coords_b.y - coords_a.y) / 2;

            Ok(Coordinates { x, y })
        }
        Instruction::From { distance, source } => {
            debug!("{target} is {distance:?} from {source}. Searching {source}...");
            let source_loc = find_location(graph, source)?;

            let x = source_loc.x + (distance.x);
            let y = source_loc.y + (distance.y);

            Ok(Coordinates { x, y })
        }
    }
}

impl str::FromStr for Target {
    type Err = Error;

    fn from_str(input: &str) -> Result<Target> {
        let (locc, rest) = input.split_once(" is ").context("Split on ' is ' failed")?;
        let loc = String::from(locc);
        let instruction: Instruction = rest.parse()?;
        Ok(Target { loc, instruction })
    }
}

impl str::FromStr for Instruction {
    type Err = Error;

    fn from_str(input: &str) -> Result<Instruction> {
        if let Some(remaining) = input.strip_prefix("at ") {
            let at_coords = remaining.parse::<Coordinates>()?;
            Ok(Instruction::At { at_coords })
        } else if let Some(remaining) = input.strip_prefix("between ") {
            let (loc_as, loc_bs) = remaining
                .split_once(" and ")
                .context("Split on ' between ' failed")?;
            let loc_a = String::from(loc_as);
            let loc_b = String::from(loc_bs);
            Ok(Instruction::Between { loc_a, loc_b })
        } else {
            let (diff_s, source_s) = input
                .split_once(" from ")
                .context("Split on ' and ' failed")?;
            let distance = diff_s.parse::<Coordinates>()?;
            let source = String::from(source_s);
            Ok(Instruction::From { distance, source })
        }
    }
}

impl str::FromStr for Coordinates {
    type Err = Error;

    fn from_str(input: &str) -> Result<Coordinates> {
        let (xs, ys) = input.split_once(',').context("Didn't split")?;
        let x = xs.parse::<i32>()?;
        let y = ys.parse::<i32>()?;
        Ok(Coordinates { x, y })
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn pt1_example() -> Result<()> {
        // Given
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        let graph: HashMap<String, Instruction> = input
            .lines()
            .map(|line| line.parse::<Target>().unwrap())
            .map(|t| (t.loc, t.instruction))
            .collect::<HashMap<String, Instruction>>();

        let loc = find_location(&graph, "SHOVEL")?;

        assert_eq!(loc, Coordinates { x: 10185, y: 13797 });
        Ok(())
    }

    #[test]
    fn parse() -> Result<()> {
        // Given
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        // When
        let parsed = input
            .lines()
            .map(|line| line.parse())
            .collect::<Result<Vec<Target>>>()?;

        // Then
        assert_eq!(
            parsed[0],
            Target {
                loc: String::from("A"),
                instruction: Instruction::At {
                    at_coords: Coordinates { x: 10606, y: 13707 }
                }
            }
        );
        assert_eq!(
            parsed[1],
            Target {
                loc: String::from("B"),
                instruction: Instruction::From {
                    distance: Coordinates { x: 17, y: -161 },
                    source: String::from("A")
                }
            }
        );

        assert_eq!(
            parsed[2],
            Target {
                loc: String::from("C"),
                instruction: Instruction::From {
                    distance: Coordinates { x: -91, y: 60 },
                    source: String::from("D")
                }
            }
        );
        assert_eq!(
            parsed[3],
            Target {
                loc: String::from("E"),
                instruction: Instruction::At {
                    at_coords: Coordinates { x: 10379, y: 13888 }
                }
            }
        );

        assert_eq!(
            parsed[4],
            Target {
                loc: String::from("G"),
                instruction: Instruction::From {
                    distance: Coordinates { x: 0, y: 0 },
                    source: String::from("H")
                }
            }
        );

        assert_eq!(
            parsed[5],
            Target {
                loc: String::from("SHOVEL"),
                instruction: Instruction::Between {
                    loc_a: String::from("F"),
                    loc_b: String::from("C")
                }
            }
        );

        assert_eq!(
            parsed[6],
            Target {
                loc: String::from("F"),
                instruction: Instruction::At {
                    at_coords: Coordinates { x: 9960, y: 13817 }
                }
            }
        );

        assert_eq!(
            parsed[7],
            Target {
                loc: String::from("D"),
                instruction: Instruction::Between {
                    loc_a: String::from("E"),
                    loc_b: String::from("B")
                }
            }
        );

        Ok(())
    }
}
