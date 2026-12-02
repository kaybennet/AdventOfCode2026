use std::cmp::Reverse;

use aoc::run;
use itertools::Itertools;

fn main() {
    let input = read();
    run("a", || solve_a(&input));
    run("b", || solve_b(&input));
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
