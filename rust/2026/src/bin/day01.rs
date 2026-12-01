use std::collections::HashMap;

fn main() {
    let ids: Vec<i32> = aoc::load_to_vec("./data/day01.input");

    let counts = ids.into_iter().fold(HashMap::new(), |mut counts, elem| {
        *counts.entry(elem).or_insert(0) += 1;
        counts
    });

    let counts_asc = sort(counts);

    let n = counts_asc.len();
    let pt1: i32 = counts_asc[n - 3..n].iter().map(|a| a.0).product::<i32>();
    println!("Part 1: {pt1}");

    let pt2: i32 = counts_asc[0..3].iter().map(|a| a.0).product::<i32>();
    println!("Part 2: {pt2}");
}

fn sort(counts: HashMap<i32, i32>) -> Vec<(i32, i32)> {
    let mut counts: Vec<(i32, i32)> = counts.into_iter().collect();
    counts.sort_by_key(|a| a.1);
    counts
}
