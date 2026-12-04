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
        .map(|instr| {
            (1..=instr.len())
                .map(|n| instr.as_bytes().chunks(n).collect())
                .position(chunks_are_equal)
                .unwrap() as u32
                + 1
        })
        .sum::<u32>()
}

fn chunks_are_equal(chunks: Vec<&[u8]>) -> bool {
    (0..chunks[0].len()).all(|idx| {
        chunks
            .iter()
            .filter_map(|c| c.get(idx))
            .filter(|&&b| b != b'?')
            .all_equal()
    })
}

fn read() -> Vec<String> {
    include_str!("input.txt")
        .lines()
        .map(|s| s.into())
        .collect()
}
