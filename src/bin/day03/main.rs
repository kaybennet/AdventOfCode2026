use aoc::run;
use itertools::Itertools;
use itertools::iproduct;

fn main() {
    let input = read();
    run("a", || solve_a(&input));
    run("b", || solve_b(&input));
}

fn solve_a(grid: &[Vec<bool>]) -> u32 {
    let is_square = |(offset, i, j): (usize, usize, usize)| {
        i + offset < grid.len()
            && j + offset < grid[0].len()
            && grid[i][j + offset]
            && grid[i + offset][j]
            && grid[i + offset][j + offset]
    };

    let coords = iproduct!(0..grid.len(), 0..grid[0].len());
    let max_size = grid.len().min(grid[0].len());

    coords.fold(0, |count, (i, j)| {
        if !grid[i][j] {
            return count;
        }
        (1..max_size)
            .filter(|&offset| is_square((offset, i, j)))
            .count() as u32
            + count
    })
}

fn solve_b(grid: &[Vec<bool>]) -> u32 {
    let coords = iproduct!(0..grid.len(), 0..grid[0].len());
    let max_size = grid.len().min(grid[0].len());

    let squares = |(o, i, j): (usize, usize, usize)| {
        let corners = ((i, j), (i, j + o), (i + o, j), (i + o, j + o));
        let res = (0..max_size)
            .filter_map(move |rotation| {
                let rotated = [
                    (corners.0.0, corners.0.1 + rotation),
                    (corners.1.0 + rotation, corners.1.1),
                    (
                        corners.2.0.checked_sub(rotation).unwrap_or(usize::MAX),
                        corners.2.1,
                    ),
                    (
                        corners.3.0,
                        corners.3.1.checked_sub(rotation).unwrap_or(usize::MAX),
                    ),
                ];
                if rotated
                    .iter()
                    .all(|&(i, j)| *grid.get(i).and_then(|r| r.get(j)).unwrap_or(&false))
                {
                    return Some(rotated.into_iter().sorted().collect::<Vec<_>>());
                }
                None
            })
            .collect::<Vec<_>>();
        res
    };

    let res = coords
        .flat_map(|(i, j)| (1..max_size).flat_map(move |offset| squares((offset, i, j))))
        .sorted()
        .unique();
    for f in res.clone().collect::<Vec<_>>() {
        println!("{:?}", f);
    }
    res.count() as u32
}

fn read() -> Vec<Vec<bool>> {
    include_str!("input.txt")
        .lines()
        .map(|l| l.bytes().map(|b| b == b'#').collect())
        .collect()
}
