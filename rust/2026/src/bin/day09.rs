use std::{fmt, fs, str};

use env_logger::Env;
use log::{debug, info, trace};

#[derive(PartialEq)]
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

    let pt1 = solve_pt1(grid);
    info!("Part 1: {pt1}");
}


fn solve_pt2(broken_grid: Grid) -> usize {
    let padded_grid = pad_grid(&broken_grid);
    let padded_partially_fixed_traces = fix_traces_pt1(padded_grid);
    let padded_fixed_traces = fix_traces_pt2(padded_partially_fixed_traces, (1,1), (0,1)).unwrap();
    let fixed_traces = unpad_grid(&padded_fixed_traces);
    find_cost(&fixed_traces)
}


fn fix_traces_pt2(padded_grid: Grid, (r,c): (usize, usize), (dr, dc): (usize, usize)) -> Option<Grid> {

    // Step
    // Check position validity
        // . => continue
        // # => out of bounds
        // connector => maybe done? - check done
    // Search
        // Get all 4 positions
        // Try to rule out one based on direction?
        // Explore remaining three options
            // up: |, F, 7
            // down: |, J, L
            // left: -, L, F
            // right: -, J 7



    let upper = padded_grid.data[r-1][c];
    let lower = padded_grid.data[r+1][c];
    let left = padded_grid.data[r][c-1];
    let right = padded_grid.data[r][c+1];

    None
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
    // let candidates = (1..(p_n_rows - 1))
    //     .flat_map(|pr| (1..(p_n_cols - 1)).map(move |pc| (pr, pc)))
    //     .filter(|&(pr, pc)| padded_grid[pr][pc] == '.');
    let mut found_differences = 1;

    while found_differences > 0 {
        found_differences = 0;
        for p_r in 1..(padded_grid.n_rows - 1) {
            for p_c in 1..(padded_grid.n_cols - 1) {
                if padded_grid.data[p_r][p_c] != '.' {
                    continue;
                }

                let upper = padded_grid.data[p_r - 1][p_c];
                let lower = padded_grid.data[p_r + 1][p_c];

                let left = padded_grid.data[p_r][p_c - 1];
                let right = padded_grid.data[p_r][p_c + 1];

                let may_connect_at_left = ['-', 'L', 'F'].contains(&left);
                let may_connect_at_right = ['-', '7', 'J'].contains(&right);
                let may_connect_at_upper = ['|', '7', 'F'].contains(&upper);
                let may_connect_at_lower = ['|', 'L', 'J'].contains(&lower);

                let next_char_from_connections = match (
                    may_connect_at_upper,
                    may_connect_at_lower,
                    may_connect_at_left,
                    may_connect_at_right,
                ) {
                    (true, true, false, false) => '|',
                    (true, false, true, false) => 'J',
                    (true, false, false, true) => 'L',

                    (false, true, true, false) => '7',
                    (false, true, false, true) => 'F',

                    (false, false, true, true) => '-',
                    _ => '.',
                };

                let blocked_at_left = ['#', '|', '7', 'J'].contains(&left);
                let blocked_at_right = ['#', '|', 'L', 'F'].contains(&right);
                let blocked_at_upper = ['#', '-', 'L', 'J'].contains(&upper);
                let blocked_at_lower = ['#', '-', '7', 'F'].contains(&lower);

                let next_char_from_blocked = match (
                    blocked_at_upper,
                    blocked_at_lower,
                    blocked_at_left,
                    blocked_at_right,
                ) {
                    (true, true, false, false) => '-',
                    (true, false, true, false) => 'F',
                    (true, false, false, true) => '7',

                    (false, true, true, false) => 'L',
                    (false, true, false, true) => 'J',

                    (false, false, true, true) => '|',
                    _ => '.',
                };

                let next_char = match (next_char_from_connections, next_char_from_blocked) {
                    ('.', '.') => '.',
                    ('.', c) => c,
                    (c, '.') => c,
                    (a, b) => {
                        assert_eq!(a, b);
                        a
                    }
                };

                if next_char != '.' {
                    found_differences += 1;
                }
                padded_grid.data[p_r][p_c] = next_char;
            }
        }
        trace!("{padded_grid:?}");
    }

    debug!("{padded_grid:?}");
    padded_grid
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
}
