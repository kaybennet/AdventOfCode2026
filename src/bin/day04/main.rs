use aoc::run;
use itertools::Itertools;

fn main() {
    let input = read();
    run("a", || solve(&input));
    run("b", || solve(&[input.join("")]));
}

fn solve(instr: &[String]) -> u32 {
    instr
        .iter()
        .map(|instruction| {
            (1..=instruction.len())
                .map(|chunk_size| instruction.as_bytes().chunks(chunk_size).collect())
                .position(chunks_are_equal)
                .unwrap() as u32
                + 1
        })
        .sum::<u32>()
}

fn chunks_are_equal(chunks: Vec<&[u8]>) -> bool {
    (0..chunks[0].len())
        .map(|idx| {
            chunks
                .iter()
                .filter(|&c| c.get(idx).unwrap_or(&b'?') != &b'?')
                .map(|c| c[idx])
                .collect::<Vec<_>>()
        })
        .all(|arr| arr.iter().all_equal())
}

fn read() -> Vec<String> {
    include_str!("input.txt")
        .lines()
        .map(|s| s.into())
        .collect()
}
