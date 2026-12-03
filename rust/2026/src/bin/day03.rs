use std::fs;

fn main() {
    let input = fs::read_to_string("./data/day03.input").unwrap();

    let pt1 = solve_pt1(&input);
    println!("Part 1: {pt1}");

    let pt2 = solve_pt2(&input);
    println!("Part 2: {pt2}");
}

fn solve_pt1(input: &str) -> usize {
    let grid = parse(input);

    let n_rows = grid.len();
    let n_cols = grid[0].len();

    let row_col = (0..n_rows).flat_map(|r| (0..n_cols).map(move |c| (r, c)));

    let row_col_expansion = row_col.flat_map(|(r, c)| {
        let max_square_length = std::cmp::min(n_rows - r, n_cols - c);
        (1..max_square_length).map(move |e| (r, c, e))
    });

    row_col_expansion
        .filter(|&(r, c, e)| {
            let p = &0_usize;
            grid[r][c + p] == '#'
                && grid[r + e - p][c] == '#'
                && grid[r + e][c + e - p] == '#'
                && grid[r + p][c + e] == '#'
        })
        .count()
}

fn solve_pt2(input: &str) -> usize {
    let grid = parse(input);

    let n_rows = grid.len();
    let n_cols = grid[0].len();

    let row_col = (0..n_rows).flat_map(|r| (0..n_cols).map(move |c| (r, c)));

    let row_col_expansion = row_col.flat_map(|(r, c)| {
        let max_square_length = std::cmp::min(n_rows - r, n_cols - c);
        (1..max_square_length).map(move |e| (r, c, e))
    });

    let row_col_expansion_position =
        row_col_expansion.flat_map(|(r, c, e)| (0..e).map(move |p| (r, c, e, p)));

    row_col_expansion_position
        .filter(|&(r, c, e, p)| {
            grid[r][c + p] == '#'
                && grid[r + e - p][c] == '#'
                && grid[r + e][c + e - p] == '#'
                && grid[r + p][c + e] == '#'
        })
        .count()
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part1_eg2() {
        // Given
        #[rustfmt::skip]
        let input: &str =
            ".#..#
.....
.....
.#..#
.....";

        // When
        let ans = solve_pt1(input);

        // Then
        assert_eq!(ans, 1);
    }

    #[test]
    fn part1_eg4() {
        // Given
        #[rustfmt::skip]
        let input: &str =
            "#.###
.##.#
##.##
.#.#.
.##.#";

        // When
        let ans = solve_pt1(input);

        // Then
        assert_eq!(ans, 1);
    }

    #[test]
    fn part1_eg7() {
        // Given
        #[rustfmt::skip]
        let input: &str =
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

        // When
        let ans = solve_pt1(input);

        // Then
        assert_eq!(ans, 2);
    }

    #[test]
    fn part1_eg9() {
        // Given
        #[rustfmt::skip]
        let input: &str =
            "#.#.#
.....
#.#.#
.....
#.#.#";

        // When
        let ans = solve_pt1(input);

        // Then
        assert_eq!(ans, 5);
    }

    #[test]
    fn part2_eg5() {
        // Given
        #[rustfmt::skip]
        let input: &str =
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

        // When
        let ans = solve_pt2(input);

        // Then
        assert_eq!(ans, 6);
    }

    #[test]
    fn part2_eg6() {
        // Given
        #[rustfmt::skip]
        let input: &str =
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        // When
        let ans = solve_pt2(input);

        // Then
        assert_eq!(ans, 6);
    }

    #[test]
    fn part2_eg7() {
        // Given
        #[rustfmt::skip]
        let input: &str =
            "#.###
.##.#
##.##
.#.#.
.##.#";
        // When
        let ans = solve_pt2(input);

        // Then
        assert_eq!(ans, 5);
    }
}
