use std::fs;

const WILDCARD: char = '?';

fn main() {
    let input = fs::read_to_string("./data/day04.input").unwrap();

    let pt1: usize = input
        .lines()
        .map(|line| find_minimum_period(&line.chars().collect::<Vec<_>>()))
        .sum();
    println!("Part 1: {pt1}");

    let pt2 = find_minimum_period(&input.replace('\n', "").chars().collect::<Vec<_>>());
    println!("Part 2: {pt2}");
}

fn find_minimum_period(barcode: &[char]) -> usize {
    let len = barcode.len();
    (1..len)
        .find(|&period| is_barcode_period_valid(barcode, period))
        .unwrap_or(len)
}

fn is_barcode_period_valid(barcode: &[char], period: usize) -> bool {
    (0..period)
        .map(|offset| barcode.iter().copied().skip(offset).step_by(period))
        .all(is_column_consistent)
}

fn is_column_consistent(col: impl Iterator<Item = char>) -> bool {
    let mut remaining = col.filter(|&c| c != WILDCARD);
    remaining.next().is_none_or(|cc| remaining.all(|r| r == cc))
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part1_row0() {
        // Given
        #[rustfmt::skip]
        let input: &str = "rgbrgbrgbr";

        // When
        let ans = find_minimum_period(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 3);
    }

    #[test]
    fn part1_row1() {
        // Given
        #[rustfmt::skip]
        let input: &str = "?rv";

        // When
        let ans = find_minimum_period(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 2);
    }

    #[test]
    fn part1_row2() {
        // Given
        #[rustfmt::skip]
        let input: &str = "o??v???y";

        // When
        let ans = find_minimum_period(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 5);
    }

    #[test]
    fn part1_row3() {
        // Given
        #[rustfmt::skip]
        let input: &str = "??bg?v??";

        // When
        let ans = find_minimum_period(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 4);
    }

    #[test]
    fn part1_row4() {
        // Given
        #[rustfmt::skip]
        let input: &str = "??b?????";

        // When
        let ans = find_minimum_period(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 1);
    }

    #[test]
    fn part1_row5() {
        // Given
        #[rustfmt::skip]
        let input: &str = "???";

        // When
        let ans = find_minimum_period(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 1);
    }
}
