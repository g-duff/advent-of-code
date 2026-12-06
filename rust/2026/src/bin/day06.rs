use std::collections::HashSet;
use std::{error, fs};

use env_logger::Env;
use log::{debug, info};

fn main() -> Result<(), Box<dyn error::Error>> {
    let env = Env::default().filter_or("LOG_LEVEL", "trace");
    env_logger::init_from_env(env);

    let input = fs::read_to_string("./data/day06.input").unwrap();

    let pt1 = solve_pt1(&input);
    println!("Part 1: {pt1}");

    Ok(())
}

fn solve_pt1(input: &str) -> i32 {
    // Setup
    let items = input
        .lines()
        .flat_map(|l| {
            let (lhss, rhss) = l.split_once('-').unwrap();
            let lhs = lhss.parse::<i32>().unwrap();
            rhss.split(',')
                .map(move |s| (lhs, s.parse::<i32>().unwrap()))
        })
        .collect::<Vec<(i32, i32)>>();

    let nodes = items
        .iter()
        .fold(HashSet::new(), |mut acc: HashSet<i32>, &(lhs, rhs)| {
            acc.insert(lhs);
            acc.insert(rhs);
            acc
        });

    let l = nodes.len();
    info!("node count: {l}");

    pt1_recurse(items, nodes)
}

fn pt1_recurse(edges: Vec<(i32, i32)>, nodes: HashSet<i32>) -> i32 {
    if nodes.len() == 1 {
        return nodes.iter().copied().next().unwrap();
    }

    let node_counts: Vec<(i32, usize)> = nodes
        .iter()
        .map(|&node| {
            (
                node,
                edges
                    .iter()
                    .filter(|(lhs, rhs)| node == *lhs || node == *rhs)
                    .count(),
            )
        })
        .collect();

    let corner_nodes = node_counts
        .iter()
        .filter(|(_, c)| *c == 2)
        .map(|(n, _)| n)
        .copied()
        .collect::<HashSet<i32>>();
    let sides_nodes = node_counts
        .iter()
        .filter(|(_, c)| *c == 3)
        .map(|(n, _)| n)
        .copied()
        .collect::<HashSet<i32>>();
    debug!("Side nodes: {corner_nodes:?}");
    debug!("Corner nodes: {sides_nodes:?}");

    let next_nodes = nodes
        .difference(&corner_nodes)
        .copied()
        .collect::<HashSet<i32>>()
        .difference(&sides_nodes)
        .copied()
        .collect::<HashSet<i32>>();
    let next_edges = edges
        .iter()
        .filter(|(lhs, rhs)| next_nodes.contains(lhs) && next_nodes.contains(rhs))
        .copied()
        .collect::<Vec<(i32, i32)>>();

    pt1_recurse(next_edges, next_nodes)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn pt1() -> Result<(), Box<dyn error::Error>> {
        // Given

        // When

        // Then
        Ok(())
    }
}
