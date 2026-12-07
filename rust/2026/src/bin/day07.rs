use std::collections::HashMap;
use std::{fs, str};

use anyhow::{Context, Error, Result};
use env_logger::Env;
use log::debug;

#[derive(PartialEq, Debug)]
struct Target {
    loc: String,
    instruction: Instruction,
}

#[derive(PartialEq, Debug)]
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

#[derive(PartialEq, Debug)]
struct Coordinates {
    x: i32,
    y: i32,
}

fn main() -> Result<()> {
    let env = Env::default().filter_or("LOG_LEVEL", "trace");
    env_logger::init_from_env(env);

    let input = fs::read_to_string("./data/day07.input").unwrap();

    let graph: HashMap<String, Instruction> = input.lines()
        .map(|line| line.parse::<Target>().unwrap())
        .map(|t| (t.loc, t.instruction))
        .collect::<HashMap<String, Instruction>>();

    let pt1 = find_location(&graph, "SHOVEL")?;
    println!("Part 1: {pt1:?}");

    Ok(())
}


fn find_location(graph: &HashMap<String, Instruction>, target: &str) -> Result<Coordinates> {
    let next_instruction = graph.get(target).context("Target not found")?;

    match next_instruction {
        Instruction::At { at_coords } => {
            debug!("{target} at {at_coords:?}");
            Ok(Coordinates {x: at_coords.x, y:at_coords.y })
        },
        Instruction::Between { loc_a, loc_b } => {
            debug!("{target} between {loc_a} and {loc_b}. Searching {loc_a}...");
            let coords_a = find_location(graph,loc_a)?;

            debug!("{target} between {loc_a} and {loc_b}. Searching {loc_b}...");
            let coords_b = find_location(graph,loc_b)?;

            let x = coords_a.x + (coords_b.x-coords_a.x)/2;
            let y = coords_a.y + (coords_b.y-coords_a.y)/2;

            Ok(Coordinates {x,y})
        },
        Instruction::From { distance, source } => {
            debug!("{target} is {distance:?} from {source}. Searching {source}...");
            let source_loc = find_location(graph,source)?;

            let x = source_loc.x + (distance.x);
            let y = source_loc.y + (distance.y);

            Ok(Coordinates {x,y})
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

        let graph: HashMap<String, Instruction> = input.lines()
            .map(|line| line.parse::<Target>().unwrap())
            .map(|t| (t.loc, t.instruction))
            .collect::<HashMap<String, Instruction>>();

        let loc = find_location(&graph,"SHOVEL")?;

        assert_eq!(loc, Coordinates {x: 10185, y: 13797});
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
