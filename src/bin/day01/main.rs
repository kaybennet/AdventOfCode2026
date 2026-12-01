use std::cmp::Reverse;

use itertools::Itertools;

fn main() {
    println!("{:?}", solve_a(&read()));
    println!("{:?}", solve_b(&read()));
}

fn solve_a(nums: &[u32]) -> u32 {
    nums.iter()
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, c)| Reverse(c))
        .take(3)
        .map(|(v, _)| v)
        .product()
}

fn solve_b(nums: &[u32]) -> u32 {
    nums.iter()
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, c)| c)
        .take(3)
        .map(|(v, _)| v)
        .product()
}

fn read() -> Vec<u32> {
    let input = include_str!("input.txt");
    input.lines().map(|l| l.parse().unwrap()).collect()
}
