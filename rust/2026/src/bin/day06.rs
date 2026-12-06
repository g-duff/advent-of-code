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

    let items = input
        .lines()
        .flat_map(|l| {
            let (lhss, rhss) = l.split_once('-').unwrap();
            let lhs = lhss.parse::<i32>().unwrap();
            rhss.split(',')
                .map(move |s| (lhs, s.parse::<i32>().unwrap()))
        })
        .collect::<HashSet<(i32, i32)>>();

    let nodes = items
        .iter()
        .fold(HashSet::new(), |mut acc: HashSet<i32>, &(lhs, rhs)| {
            acc.insert(lhs);
            acc.insert(rhs);
            acc
        });

    let grid = rebuild_grid(items,nodes);
    solve_pt2(grid);
    Ok(())
}

fn solve_pt2(grid: Vec<Vec<i32>>) {


    let target_coords = [
        (1 , 47,30),
        (2 , 29,59),
        (3 , 56,35),

    ];

    let mut source_coords: Vec<(i32, i32,i32)> = vec![(0,0,0);4];
    for (r, row) in grid.iter().enumerate() {
        for (c, val) in row.iter().enumerate() {
            if [1,2,3,2026].contains(val) {
                debug!("val: {val}, row: {r}, col: {c}");
                match val {
                    1 => source_coords[0] = (*val, r as i32,c as i32),
                    2 => source_coords[1] = (*val, r as i32,c as i32),
                    3 => source_coords[2] = (*val, r as i32,c as i32),
                    2026 => source_coords[3] = (*val, r as i32,c as i32),
                    _ => panic!("value not searched for"),
                }
            }
        }
    }

    for (val,r,c) in source_coords.iter() {
        info!("val: {val}, row: {r}, col: {c}");
    }

    let u1 = [
        source_coords[1].1-source_coords[0].1,
        source_coords[1].2-source_coords[0].2
    ];

    let u2 = [
        source_coords[2].1-source_coords[0].1,
        source_coords[2].2-source_coords[0].2
    ];


    let v1 = [
        target_coords[1].1-target_coords[0].1,
        target_coords[1].2-target_coords[0].2
    ];

    let v2 = [
        target_coords[2].1-target_coords[0].1,
        target_coords[2].2-target_coords[0].2
    ];
    let determinent = u1[0] * u2[1] - u2[0] * u1[1];
    assert_ne!(determinent, 0, "reference lights are collinear");

    // adjugate of U (columns u1, u2) and the matrix V (columns v1, v2)
    let u_adjugate = [[u2[1], -u2[0]], [-u1[1], u1[0]]];
    let v_columns = [[v1[0], v2[0]], [v1[1], v2[1]]];

    // orientation = V · adj(U) / det(U), kept in integers
    let orientation: [[i32; 2]; 2] = [0usize, 1].map(|row| {
        [0usize, 1].map(|col| {
            let numerator = v_columns[row][0] * u_adjugate[0][col]
                + v_columns[row][1] * u_adjugate[1][col];
            assert_eq!(numerator % determinent, 0, "grid is not a rigid image of the targets");
            numerator / determinent
        })
    });
    assert!(orientation.iter().flatten().all(|entry| entry.abs() <= 1));
    debug!("orientation: {orientation:?}");

    // move light 2026 by its offset from light 1, oriented, then add light 1's target
    let (_, anchor_row, anchor_col) = source_coords[0];
    let (_, anchor_x, anchor_y) = target_coords[0];
    let (_, row_2026, col_2026) = source_coords[3];
    let offset = [row_2026 - anchor_row, col_2026 - anchor_col];

    let x = anchor_x + orientation[0][0] * offset[0] + orientation[0][1] * offset[1];
    let y = anchor_y + orientation[1][0] * offset[0] + orientation[1][1] * offset[1];
    println!("Part 2: {x},{y}");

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

fn rebuild_grid(mut edges: HashSet<(i32, i32)>, nodes: HashSet<i32>) -> Vec<Vec<i32>> {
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
    let mut corner_edges = edges
        .iter()
        .filter(|(lhs,rhs)| corner_nodes.contains(lhs) || corner_nodes.contains(rhs))
        .copied()
        .collect::<HashSet<(i32,i32)>>();
    
    let sides_nodes = node_counts
        .iter()
        .filter(|(_, c)| c == &3)
        .map(|(n, _)| n)
        .copied()
        .collect::<HashSet<i32>>();
    let mut sides_edges = edges
        .iter()
        .filter(|(lhs,rhs)| sides_nodes.contains(lhs) && sides_nodes.contains(rhs))
        .copied()
        .collect::<HashSet<(i32, i32)>>();

    debug!("Side nodes: {sides_nodes:?}");
    debug!("Side edges: {sides_edges:?}");
    debug!("Corner nodes: {corner_nodes:?}");
    debug!("Corner edges: {corner_edges:?}");

    let square_side_length = nodes.len().isqrt();
    let mut grid = vec![vec![0;square_side_length];square_side_length];

    // build top side
    let cn = *corner_nodes.iter().next().unwrap();
    debug!("cn: {cn}");
    grid[0][0] = cn;
    let (nlhs,nrhs) = corner_edges.iter().copied().find(|(lhs,rhs)| lhs==&cn || rhs==&cn).unwrap();
    corner_edges.remove(&(nlhs, nrhs));
    corner_edges.remove(&(nrhs, nlhs));

    grid[0][1] = if cn==nlhs {nrhs} else {nlhs};
    for i in 2..(square_side_length-1) {
        let one_side = grid[0][i-1];
        let (lhs,rhs) = sides_edges.iter().cloned().find(|(lhs,rhs)| lhs==&one_side || rhs==&one_side).unwrap();
        let next_item = { if lhs==one_side {rhs} else {lhs}};
        sides_edges.remove(&(one_side,next_item));
        sides_edges.remove(&(next_item,one_side));
        edges.remove(&(one_side,next_item));
        edges.remove(&(next_item,one_side));
        grid[0][i] = next_item;
    }

    let (rlhs,rrhs) = corner_edges.iter().cloned().find(|(lhs,rhs)| lhs==&grid[0][square_side_length-2] || rhs==&grid[0][square_side_length-2]).unwrap();
    grid[0][square_side_length-1] = if grid[0][square_side_length-2]==rlhs {rrhs} else {rlhs};
    let frow = &grid[0];
    debug!("{frow:?}");
    // debug!("{grid:?}");



    //
    // Build rows
    //
    for r in 1..(square_side_length) {
        // Get the side first - it will be the only remaining side node connected to the lhs node
        // immediately above
        let anchor = grid[r-1][0];

        debug!("anchor: {anchor}");
        // debug!("sides edges: {sides_edges:?}");
        let (row_lhs,row_rhs) = match sides_edges.iter().cloned().find(|(lhs,rhs)| lhs==&anchor || rhs==&anchor) {
            Some(tp) => tp,
            None => corner_edges.iter().cloned().find(|(lhs,rhs)| lhs==&anchor || rhs==&anchor).unwrap() 
        };
        sides_edges.remove(&(row_lhs,row_rhs));
        sides_edges.remove(&(row_rhs,row_lhs));
        corner_edges.remove(&(row_rhs,row_lhs));
        corner_edges.remove(&(row_lhs,row_rhs));
        edges.remove(&(row_rhs,row_lhs));
        edges.remove(&(row_lhs,row_rhs));
        
        grid[r][0] = if anchor==row_lhs {row_rhs} else {row_lhs};

        for c in 1..(square_side_length) {
            let node_upper = grid[r-1][c];
            let node_left = grid[r][c-1];

            let new_next_candidates = edges.iter().cloned().filter(|(lhs,rhs)| {
                [node_upper, node_left].contains(lhs) || 
                [node_upper, node_left].contains(rhs)
            }).flat_map(|(lhs,rhs)| vec![lhs,rhs])
            .filter(|x| ![node_upper, node_left].contains(x))
            .collect::<Vec<i32>>();

            let new_next = new_next_candidates.iter().find(|x| new_next_candidates.iter().filter(|y| x==y).count() == 2).unwrap();

            grid[r][c] = *new_next;

            edges.remove(&(*new_next, node_upper));
            edges.remove(&(node_upper, *new_next));

            edges.remove(&(*new_next, node_left));
            edges.remove(&(node_left, *new_next));

        }

        let rr = &grid[r];
        debug!("{r}: {rr:?}");
    }
    grid
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn reconstruct_grid() {
        // Given
        let input = 
"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        // When
    let items = input
        .lines()
        .flat_map(|l| {
            let (lhss, rhss) = l.split_once('-').unwrap();
            let lhs = lhss.parse::<i32>().unwrap();
            rhss.split(',')
                .map(move |s| (lhs, s.parse::<i32>().unwrap()))
        })
        .collect::<HashSet<(i32, i32)>>();

    let nodes = items
        .iter()
        .fold(HashSet::new(), |mut acc: HashSet<i32>, &(lhs, rhs)| {
            acc.insert(lhs);
            acc.insert(rhs);
            acc
        });

        let grid = rebuild_grid(items,nodes);

        let mut corners = vec![grid[0][0],grid[0][2], grid[2][0],grid[2][2]];
        corners.sort();

        // Then
        assert_eq!(grid[1][1], 6);
        assert_eq!(corners, vec![2,3,4,7]);
    }
}
