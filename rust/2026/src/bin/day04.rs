use std::fs;

use std::collections::{HashMap, HashSet};

fn main() {
    let input = fs::read_to_string("./data/day04.input").unwrap();

    let pt1: usize = input.lines().map(|line| solve_row(&line.chars().collect::<Vec<_>>())).sum();
    println!("Part 1: {pt1}");

    let pt2 = solve_row( &input.replace('\n', "").chars().collect::<Vec<_>>());
    println!("Part 2: {pt2}");
}


fn solve_row(barcode: &[char]) -> usize {

    let len = barcode.len();

    let mut minn = len;

    for radix in (1..(len)).rev() {

        let candidates = (0..len)
            .map(|idx| (idx, idx%radix))
            .fold(HashMap::new(), |mut acc: HashMap<usize, Vec<usize>>, (idx_linear, idx_looping)| {
                acc.entry(idx_looping).or_insert(vec![]).push(idx_linear);
                acc
            });

        if candidates.iter().all(|(idx_looping, idxes_linear)| {
            let mut seen = idxes_linear.iter().map(|idx| barcode[*idx]).collect::<HashSet<char>>();
            seen.insert(barcode[*idx_looping]);
            seen.take(&'?'); 

            let s = seen.len();

            s==1 || s==0
        }) {
            minn = radix;
        }
    }

    minn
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
        let ans = solve_row(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 3);
    }

    #[test]
    fn part1_row1() {
        // Given
        #[rustfmt::skip]
        // 1 "?rv"
        let input: &str = "?rv";

        // When
        let ans = solve_row(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 2);
    }

    #[test]
    fn part1_row2() {
        // Given
        #[rustfmt::skip]
        // 2 "o??v???y"
        let input: &str = "o??v???y";

        // When
        let ans = solve_row(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 5);
    }

    #[test]
    fn part1_row3() {
        // Given
        #[rustfmt::skip]
        // 3 "??bg?v??"
        let input: &str = "??bg?v??";

        // When
        let ans = solve_row(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 4);
    }

    #[test]
    fn part1_row4() {
        // Given
        #[rustfmt::skip]
        // 4 "??b?????"
        let input: &str = "??b?????";

        // When
        let ans = solve_row(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 1);
    }

    #[test]
    fn part1_row5() {
        // Given
        #[rustfmt::skip]
        let input: &str = "???";

        // When
        let ans = solve_row(&input.chars().collect::<Vec<char>>());

        // Then
        assert_eq!(ans, 1);
    }
}
