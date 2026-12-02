use aoc::run;
use itertools::Itertools;
use std::cmp::Reverse;

fn main() {
    let input = read();
    run("a", || solve_a(&input));
    run("b", || solve_b(&input));
    run("b_alt", || solve_b_alt(&input));
}

fn solve_a(waypoints: &str) -> u32 {
    waypoints.bytes().fold(0, |pos, b| {
        let next = pos + 1;
        next + (idx(b) + 6 - next % 6) % 6
    })
}

fn solve_b(waypoints: &str) -> u32 {
    let counts = waypoints.bytes().chain([b'r']).counts();
    counts.iter().map(|(_, c)| *c as u32 - 1).sum::<u32>() * 6
        + counts
            .into_iter()
            .sorted_unstable_by_key(|&(b, _)| (b != b'r', Reverse(idx(b))))
            .tuple_windows()
            .fold(0, |res, ((a, _), (b, _))| res + (idx(b) + 6 - idx(a)) % 6)
}

fn solve_b_alt(waypoints: &str) -> u32 {
    solve_a(
        &waypoints
            .chars()
            .counts()
            .into_iter()
            .sorted_unstable_by_key(|&(b, _)| (b != 'r', Reverse(idx(b as u8))))
            .fold(vec![], |mut s, (c, _)| {
                s.push(c);
                s
            })
            .into_iter()
            .collect::<String>(),
    )
}

fn idx(byte: u8) -> u32 {
    b"roygbv".iter().position(|&c| c == byte).unwrap() as u32
}

fn read() -> String {
    include_str!("input.txt").lines().next().unwrap().into()
}
