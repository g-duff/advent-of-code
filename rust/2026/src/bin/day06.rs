use std::collections::HashSet;
use std::{error, fs};

use env_logger::Env;
use log::{debug, info};

struct GridPosition {
    row: usize,
    col: usize,
}

struct Coordinates {
    x: i32,
    y: i32,
}

type GraphEdge = (i32, i32);

fn main() -> Result<(), Box<dyn error::Error>> {
    let env = Env::default().filter_or("LOG_LEVEL", "trace");
    env_logger::init_from_env(env);

    let input = fs::read_to_string("./data/day06.input").unwrap();

    let edges = parse_to_edges(&input)?;
    let nodes = nodes_of(&edges);

    let node_count = nodes.len();
    info!("node count: {node_count}");

    let pt1 = pt1_recurse(&edges, &nodes);
    println!("Part 1: {pt1}");

    let grid = rebuild_grid(edges, nodes);
    solve_pt2(&grid);
    Ok(())
}

fn parse_to_edges(input: &str) -> Result<HashSet<GraphEdge>, Box<dyn error::Error>> {
    input
        .lines()
        .flat_map(|l| parse_line(l).unwrap())
        .map(|(lhs, rhs)| Ok((lhs.parse::<i32>()?, rhs.parse::<i32>()?)))
        .collect::<Result<HashSet<_>, _>>()
}

fn parse_line(line: &str) -> Result<impl Iterator<Item = (&str, &str)>, Box<dyn error::Error>> {
    let (lhs, rhs) = line.split_once('-').unwrap();
    Ok(rhs.split(',').map(move |s| (lhs, s)))
}

fn nodes_of(edges: &HashSet<GraphEdge>) -> HashSet<i32> {
    edges
        .iter()
        .flat_map(|&(lhs, rhs)| [lhs, rhs])
        .collect::<HashSet<i32>>()
}

fn solve_pt2(grid: &[Vec<i32>]) {
    // let target_coords = [(47, 30, 1), (29, 59, 2), (56, 35, 3)];
    let target_coords = [
        Coordinates { x: 47, y: 30 }, 
        Coordinates { x: 29, y: 59 }, 
        Coordinates { x: 56, y: 35 }
    ];

    let source_positions = [
        locate(grid, 1).unwrap(),
        locate(grid, 2).unwrap(),
        locate(grid, 3).unwrap(),
    ];

    let position_2026 = locate(grid,2026).unwrap();

    let Coordinates {x,y} = orient(source_positions, target_coords, position_2026);

    println!("Part 2: {x},{y}");
}

fn locate(grid: &[Vec<i32>], id: i32) -> Option<GridPosition> {
    grid.iter()
        .enumerate()
        .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, &val)| (r, c, val)))
        .find(|&(_, _, val)| val == id)
        .map(|(row, col, _)| GridPosition { row, col })
}

fn orient(source: [GridPosition; 3], target: [Coordinates; 3], point: GridPosition) -> Coordinates {

    let u1 = [
        (source[1].row as i32) - (source[0].row as i32),
        (source[1].col as i32) - (source[0].col as i32),
    ];

    let u2 = [
        (source[2].row as i32) - (source[0].row as i32),
        (source[2].col as i32) - (source[0].col as i32),
    ];

    let v1 = [
        target[1].x - target[0].x,
        target[1].y - target[0].y,
    ];

    let v2 = [
        target[2].x - target[0].x,
        target[2].y - target[0].y,
    ];
    let determinent = u1[0] * u2[1] - u2[0] * u1[1];
    assert_ne!(determinent, 0, "reference lights are collinear");

    // adjugate of U (columns u1, u2) and the matrix V (columns v1, v2)
    let u_adjugate = [[u2[1], -u2[0]], [-u1[1], u1[0]]];
    let v_columns = [[v1[0], v2[0]], [v1[1], v2[1]]];

    // orientation = V · adj(U) / det(U), kept in integers
    let orientation: [[i32; 2]; 2] = [0usize, 1].map(|row| {
        [0usize, 1].map(|col| {
            let numerator =
                v_columns[row][0] * u_adjugate[0][col] + v_columns[row][1] * u_adjugate[1][col];
            assert_eq!(
                numerator % determinent,
                0,
                "grid is not a rigid image of the targets"
            );
            numerator / determinent
        })
    });
    assert!(orientation.iter().flatten().all(|entry| entry.abs() <= 1));
    debug!("orientation: {orientation:?}");

    // move light 2026 by its offset from light 1, oriented, then add light 1's target
    let anchor_row  = source[0].row as i32;
    let anchor_col = source[0].col as i32;

    let anchor_x = target[0].x;
    let anchor_y = target[0].y;

    let row_2026 = point.row as i32;
    let col_2026 = point.col as i32;


    let offset = [row_2026 - anchor_row, col_2026 - anchor_col];

    let x = anchor_x + orientation[0][0] * offset[0] + orientation[0][1] * offset[1];
    let y = anchor_y + orientation[1][0] * offset[0] + orientation[1][1] * offset[1];

    Coordinates {x,y}
}

fn pt1_recurse(edges: &HashSet<GraphEdge>, nodes: &HashSet<i32>) -> i32 {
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
        .filter(|(_, c)| c == &2)
        .map(|(n, _)| n)
        .copied()
        .collect::<HashSet<i32>>();
    let sides_nodes = node_counts
        .iter()
        .filter(|(_, c)| c == &3)
        .map(|(n, _)| n)
        .copied()
        .collect::<HashSet<i32>>();
    debug!("Side nodes: {sides_nodes:?}");
    debug!("Corner nodes: {corner_nodes:?}");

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
        .collect::<HashSet<GraphEdge>>();

    pt1_recurse(&next_edges, &next_nodes)
}

fn rebuild_grid(mut edges: HashSet<GraphEdge>, nodes: HashSet<i32>) -> Vec<Vec<i32>> {
    let corner_nodes = nodes_with_degree(&edges,&nodes,2);
    let mut corner_edges = edges
        .iter()
        .filter(|(lhs, rhs)| corner_nodes.contains(lhs) || corner_nodes.contains(rhs))
        .copied()
        .collect::<HashSet<GraphEdge>>();

    let sides_nodes = nodes_with_degree(&edges,&nodes,3);
    let mut sides_edges = edges
        .iter()
        .filter(|(lhs, rhs)| sides_nodes.contains(lhs) && sides_nodes.contains(rhs))
        .copied()
        .collect::<HashSet<GraphEdge>>();

    debug!("Side nodes: {sides_nodes:?}");
    debug!("Side edges: {sides_edges:?}");
    debug!("Corner nodes: {corner_nodes:?}");
    debug!("Corner edges: {corner_edges:?}");

    let square_side_length = nodes.len().isqrt();
    let mut grid = vec![vec![0; square_side_length]; square_side_length];

    // build top side
    let cn = *corner_nodes.iter().next().unwrap();
    debug!("cn: {cn}");
    grid[0][0] = cn;
    let (nlhs, nrhs) = corner_edges
        .iter()
        .copied()
        .find(|(lhs, rhs)| lhs == &cn || rhs == &cn)
        .unwrap();

    remove_edge(&mut corner_edges, (nlhs, nrhs));

    grid[0][1] = if cn == nlhs { nrhs } else { nlhs };
    for i in 2..(square_side_length - 1) {
        let one_side = grid[0][i - 1];
        let (lhs, rhs) = sides_edges
            .iter()
            .cloned()
            .find(|(lhs, rhs)| lhs == &one_side || rhs == &one_side)
            .unwrap();
        let next_item = { if lhs == one_side { rhs } else { lhs } };

        remove_edge(&mut sides_edges, (one_side, next_item));
        remove_edge(&mut edges, (one_side, next_item));

        grid[0][i] = next_item;
    }

    let (rlhs, rrhs) = corner_edges
        .iter()
        .cloned()
        .find(|(lhs, rhs)| {
            lhs == &grid[0][square_side_length - 2] || rhs == &grid[0][square_side_length - 2]
        })
        .unwrap();
    grid[0][square_side_length - 1] = if grid[0][square_side_length - 2] == rlhs {
        rrhs
    } else {
        rlhs
    };
    let frow = &grid[0];
    debug!("{frow:?}");
    // debug!("{grid:?}");

    //
    // Build rows
    //
    for r in 1..(square_side_length) {
        // Get the side first - it will be the only remaining side node connected to the lhs node
        // immediately above
        let anchor = grid[r - 1][0];

        debug!("anchor: {anchor}");
        let (row_lhs, row_rhs) = match sides_edges
            .iter()
            .cloned()
            .find(|(lhs, rhs)| lhs == &anchor || rhs == &anchor)
        {
            Some(tp) => tp,
            None => corner_edges
                .iter()
                .cloned()
                .find(|(lhs, rhs)| lhs == &anchor || rhs == &anchor)
                .unwrap(),
        };

        remove_edge(&mut sides_edges, (row_lhs, row_rhs));
        remove_edge(&mut corner_edges, (row_lhs, row_rhs));
        remove_edge(&mut edges, (row_lhs, row_rhs));

        grid[r][0] = if anchor == row_lhs { row_rhs } else { row_lhs };

        for c in 1..(square_side_length) {
            let node_upper = grid[r - 1][c];
            let node_left = grid[r][c - 1];

            let new_next_candidates = edges
                .iter()
                .cloned()
                .filter(|(lhs, rhs)| {
                    [node_upper, node_left].contains(lhs) || [node_upper, node_left].contains(rhs)
                })
                .flat_map(|(lhs, rhs)| vec![lhs, rhs])
                .filter(|x| ![node_upper, node_left].contains(x))
                .collect::<Vec<i32>>();

            let new_next = new_next_candidates
                .iter()
                .find(|x| new_next_candidates.iter().filter(|y| x == y).count() == 2)
                .unwrap();

            grid[r][c] = *new_next;

            remove_edge(&mut edges, (*new_next, node_upper));
            remove_edge(&mut edges, (*new_next, node_left));
        }

        let rr = &grid[r];
        debug!("{r}: {rr:?}");
    }
    grid
}

fn nodes_with_degree(edges: &HashSet<(i32, i32)>, nodes: &HashSet<i32>, degree: usize) -> HashSet<i32> {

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

    node_counts
        .iter()
        .filter(|(_, c)| c == &degree)
        .map(|(n, _)| n)
        .copied()
        .collect::<HashSet<i32>>()
}

fn remove_edge(edges: &mut HashSet<GraphEdge>, edge: GraphEdge) {
    edges.remove(&(edge.0, edge.1));
    edges.remove(&(edge.1, edge.0));
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn reconstruct_grid() -> Result<(), Box<dyn error::Error>> {
        // Given
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        // When
        let edges = parse_to_edges(input)?;
        let nodes = nodes_of(&edges);
        let grid = rebuild_grid(edges, nodes);

        let mut corners = vec![grid[0][0], grid[0][2], grid[2][0], grid[2][2]];
        corners.sort();

        // Then
        assert_eq!(grid[1][1], 6);
        assert_eq!(corners, vec![2, 3, 4, 7]);
        Ok(())
    }
}
