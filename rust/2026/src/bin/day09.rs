use std::collections::HashSet;
use std::{fmt, fs, str};

use env_logger::Env;
use log::{debug, info, trace};

#[derive(PartialEq, Clone)]
struct Grid {
    data: Vec<Vec<char>>,
    n_rows: usize,
    n_cols: usize,
}

fn main() {
    let env = Env::default().filter_or("LOG_LEVEL", "info");
    env_logger::init_from_env(env);

    let input = fs::read_to_string("./data/day09.input").unwrap();

    let grid = parse(&input);

    let pt1 = solve_pt1(grid.clone());
    info!("Part 1: {pt1}");

    let pt2 = solve_pt2(grid.clone());
    info!("Part 2: {pt2}");
}

fn solve_pt2(broken_grid: Grid) -> usize {
    let padded_grid = pad_grid(&broken_grid);
    let padded_fixed_traces = fix_traces_pt2(padded_grid).unwrap();
    let fixed_traces = unpad_grid(&padded_fixed_traces);
    find_cost(&fixed_traces)
}

fn fix_traces_pt2(mut padded_grid: Grid) -> Option<Grid> {
    padded_grid = fix_traces_pt1(padded_grid);

    // At this point, we know no remaining positions can be deteministically fixed
    let mut positions_to_fix = (1..(padded_grid.n_rows - 1))
        .flat_map(|pr| (1..(padded_grid.n_cols - 1)).map(move |pc| (pr, pc)))
        .filter(|&(pr, pc)| padded_grid.data[pr][pc] == '.')
        .map(|(pr, pc)| (pr, pc, may_connect(&padded_grid, (pr, pc))))
        .map(|(pr, pc, mc)| (mc.len(), pr, pc, mc))
        .collect::<Vec<_>>();

    if positions_to_fix.is_empty() {
        return Some(padded_grid);
    }

    if positions_to_fix.iter().all(|&(c, _, _, _)| c == 0) {
        return None;
    }

    positions_to_fix.sort_by_key(|a| a.0);

    let (_, pr, pc, mc) = &positions_to_fix[0];

    for ch in mc {
        let mut next_grid = padded_grid.clone();
        next_grid.data[*pr][*pc] = *ch;
        let gridback = fix_traces_pt2(next_grid);

        match gridback {
            Some(gg) => {
                if check_single_loop(&gg) {
                    return Some(gg);
                } else {
                    continue;
                }
            }
            None => continue,
        }
    }
    None
}

fn check_single_loop(grid: &Grid) -> bool {
    let mut r: i32 = 1;
    let mut c: i32 = 1;

    let mut dr: i32 = 0;
    let mut dc: i32 = 1;

    let must_visit_count: usize = grid
        .data
        .iter()
        .map(|rows| rows.iter().filter(move |&c| c != &'#').count())
        .sum();

    let mut visited: HashSet<(i32, i32)> = HashSet::new();

    while !visited.contains(&(r, c)) {
        visited.insert((r, c));

        r += dr;
        c += dc;

        (dr, dc) = match (grid.data[r as usize][c as usize], dr, dc) {
            ('|', -1, 0) => (-1, 0),
            ('|', 1, 0) => (1, 0),
            ('-', 0, 1) => (0, 1),
            ('-', 0, -1) => (0, -1),
            ('L', 1, 0) => (0, 1),
            ('L', 0, -1) => (-1, 0),
            ('J', 1, 0) => (0, -1),
            ('J', 0, 1) => (-1, 0),
            ('7', 0, 1) => (1, 0),
            ('7', -1, 0) => (0, -1),
            ('F', -1, 0) => (0, 1),
            ('F', 0, -1) => (1, 0),
            _ => return false,
        };
    }

    must_visit_count == visited.len()
}

fn solve_pt1(broken_grid: Grid) -> usize {
    let padded_grid = pad_grid(&broken_grid);
    let padded_fixed_traces = fix_traces_pt1(padded_grid);
    let fixed_traces = unpad_grid(&padded_fixed_traces);
    find_cost(&fixed_traces)
}

fn find_cost(grid: &Grid) -> usize {
    grid.data
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter().enumerate().map(move |(c, ch)| {
                let base = match ch {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0,
                };
                base * (1 + r + c * 1000)
            })
        })
        .sum()
}

fn fix_traces_pt1(mut padded_grid: Grid) -> Grid {
    let positions_to_fix = (1..(padded_grid.n_rows - 1))
        .flat_map(|pr| (1..(padded_grid.n_cols - 1)).map(move |pc| (pr, pc)))
        .filter(|&(pr, pc)| padded_grid.data[pr][pc] == '.')
        .collect::<Vec<(usize, usize)>>();

    let mut found_fixes = 0;
    for (pr, pc) in positions_to_fix {
        match must_connect(&padded_grid, (pr, pc)) {
            Some(ch) => {
                padded_grid.data[pr][pc] = ch;
                found_fixes += 1;
            }
            None => {
                let new_piece_candidates = may_connect(&padded_grid, (pr, pc));
                trace!("{new_piece_candidates:?}");

                if new_piece_candidates.len() == 1 {
                    padded_grid.data[pr][pc] = new_piece_candidates[0];
                    found_fixes += 1;
                }
            }
        }
    }

    if found_fixes == 0 {
        debug!("{padded_grid:?}");
        padded_grid
    } else {
        trace!("{padded_grid:?}");
        fix_traces_pt1(padded_grid)
    }
}

fn may_connect(padded_grid: &Grid, (p_r, p_c): (usize, usize)) -> Vec<char> {
    let upper = padded_grid.data[p_r - 1][p_c];
    let lower = padded_grid.data[p_r + 1][p_c];
    let left = padded_grid.data[p_r][p_c - 1];
    let right = padded_grid.data[p_r][p_c + 1];

    let blocked_at_upper = ['#', '-', 'L', 'J'].contains(&upper);
    let blocked_at_lower = ['#', '-', '7', 'F'].contains(&lower);
    let blocked_at_left = ['#', '|', '7', 'J'].contains(&left);
    let blocked_at_right = ['#', '|', 'L', 'F'].contains(&right);

    let mut candidates = vec!['|', '-', 'L', 'J', '7', 'F'];

    if blocked_at_upper {
        candidates.retain(|ch| !['|', 'J', 'L'].contains(ch))
    }

    if blocked_at_lower {
        candidates.retain(|ch| !['|', 'F', '7'].contains(ch))
    }

    if blocked_at_left {
        candidates.retain(|ch| !['-', 'J', '7'].contains(ch))
    }

    if blocked_at_right {
        candidates.retain(|ch| !['-', 'F', 'L'].contains(ch))
    }
    candidates
}

fn must_connect(padded_grid: &Grid, (p_r, p_c): (usize, usize)) -> Option<char> {
    let upper = padded_grid.data[p_r - 1][p_c];
    let lower = padded_grid.data[p_r + 1][p_c];

    let left = padded_grid.data[p_r][p_c - 1];
    let right = padded_grid.data[p_r][p_c + 1];

    let may_connect_at_upper = ['|', '7', 'F'].contains(&upper);
    let may_connect_at_lower = ['|', 'L', 'J'].contains(&lower);
    let may_connect_at_left = ['-', 'L', 'F'].contains(&left);
    let may_connect_at_right = ['-', '7', 'J'].contains(&right);

    match (
        may_connect_at_upper,
        may_connect_at_lower,
        may_connect_at_left,
        may_connect_at_right,
    ) {
        (true, true, false, false) => Some('|'),
        (true, false, true, false) => Some('J'),
        (true, false, false, true) => Some('L'),

        (false, true, true, false) => Some('7'),
        (false, true, false, true) => Some('F'),

        (false, false, true, true) => Some('-'),
        _ => None,
    }
}

fn parse(input: &str) -> Grid {
    let data: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let n_rows = data.len();
    let n_cols = data[0].len();
    Grid {
        data,
        n_rows,
        n_cols,
    }
}

fn pad_grid(
    Grid {
        n_rows,
        n_cols,
        data: unpadded_grid,
    }: &Grid,
) -> Grid {
    let mut padded_grid: Vec<Vec<char>> =
        (0..(n_rows + 2)).map(|_| vec!['#'; n_cols + 2]).collect();
    for r in 0..*n_rows {
        for c in 0..*n_cols {
            padded_grid[r + 1][c + 1] = unpadded_grid[r][c];
        }
    }

    let padded_n_rows = padded_grid.len();
    let padded_n_cols = padded_grid[0].len();

    assert_eq!(padded_n_rows, n_rows + 2);
    assert_eq!(padded_n_cols, n_cols + 2);

    Grid {
        data: padded_grid,
        n_rows: padded_n_rows,
        n_cols: padded_n_cols,
    }
}

fn unpad_grid(
    Grid {
        n_rows,
        n_cols,
        data: padded_grid,
    }: &Grid,
) -> Grid {
    let mut unpadded_grid: Vec<Vec<char>> =
        (0..(n_rows - 2)).map(|_| vec!['_'; n_cols - 2]).collect();

    for r in 1..(n_rows - 1) {
        for c in 1..(n_cols - 1) {
            unpadded_grid[r - 1][c - 1] = padded_grid[r][c];
        }
    }

    let unpadded_n_rows = unpadded_grid.len();
    let unpadded_n_cols = unpadded_grid[0].len();

    assert_eq!(unpadded_n_rows, n_rows - 2);
    assert_eq!(unpadded_n_cols, n_cols - 2);

    Grid {
        data: unpadded_grid,
        n_rows: unpadded_n_rows,
        n_cols: unpadded_n_cols,
    }
}

impl fmt::Debug for Grid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Grid {
            data,
            n_rows,
            n_cols,
        } = self;
        let grid_repr = data
            .iter()
            .map(|row| row.iter().copied().collect::<String>())
            .collect::<Vec<String>>()
            .join("\n");

        write!(f, "Rows: {n_rows}, Columns: {n_cols}\n{grid_repr}")
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_fix_ex1_pt1() {
        // Given
        #[rustfmt::skip]
        let input: &str =
"...#..
......
F...F.
L..7..
......
...#..";

        // When
        let actual = unpad_grid(&fix_traces_pt1(pad_grid(&parse(input))));

        // Then

        #[rustfmt::skip]
        let expected = parse(
"F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ",
        );

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_fix_ex2_pt1() {
        // Given
        #[rustfmt::skip]
        let input: &str =
"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        // When
        let actual = unpad_grid(&fix_traces_pt1(pad_grid(&parse(input))));

        // Then

        #[rustfmt::skip]
        let expected = parse(
"F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"
        );

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_cost_pt1() {
        #[rustfmt::skip]
        let input =
"F-7
|#|
L-J";

        let actual = find_cost(&parse(input));

        assert_eq!(actual, 50104);
    }

    #[test]
    fn test_full_pt1() {
        #[rustfmt::skip]
        let input =
"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let actual = solve_pt1(parse(input));

        assert_eq!(actual, 1853455);
    }

    #[test]
    fn test_single_loop_true() {
        let input = "F-7
|#|
L-J";
        assert!(check_single_loop(&parse(input)));
    }

    #[test]
    fn test_single_loop_false() {
        let input = "F7F7
LJLJ";

        assert!(!check_single_loop(&parse(input)));
    }
}
