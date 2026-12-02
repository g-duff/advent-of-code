use std::fs;

fn main() {
    let mut input = fs::read_to_string("./data/day02.input").unwrap();
    input.insert(0, 'r');

    let pt1 = solve_pt1(&input);
    println!("Part 1: {pt1:?}");

    let pt2 = solve_pt2(&input);
    println!("Part 2: {pt2:?}");
}

fn solve_pt1(input: &str) -> i32 {
    sum_steps(&waypoints_to_values(input).collect::<Vec<_>>())
}

fn solve_pt2(input: &str) -> i32 {
    let waypoint_values = sort_descending(
        waypoints_to_values(input)
            .map(|x| if x == 0 { 6 } else { x })
            .collect::<Vec<_>>(),
    );

    sum_steps(&waypoint_values)
}

fn waypoints_to_values(input: &str) -> impl Iterator<Item = i32> {
    input.trim().chars().map(waypoint_to_value)
}

fn waypoint_to_value(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid waypoint"),
    }
}
fn sort_descending(mut v: Vec<i32>) -> Vec<i32> {
    v.sort_by_key(|&num| std::cmp::Reverse(num));
    v
}

fn sum_steps(waypoint_values: &[i32]) -> i32 {
    waypoint_values
        .array_windows::<2>()
        .map(|[former, later]| distance_between(former, later))
        .sum()
}

fn distance_between(former: &i32, later: &i32) -> i32 {
    let c = later - former;
    if c > 0 { c } else { c + 6 }
}
