use aoc::run;
use itertools::iproduct;

fn main() {
    let input = read();
    run("a", || solve(&input, |_| 0));
    run("b", || solve(&input, |o| o - 1));
}

fn solve(grid: &BooleanGrid, rotate_until: fn(usize) -> usize) -> u32 {
    iproduct!(0..grid.rows, 0..grid.cols)
        .flat_map(|pos| {
            let offsets = 1..grid.max_offset(pos);
            offsets.map(move |o| (grid, pos, o, rotate_until(o)))
        })
        .flat_map(count_squares)
        .count() as u32
}

fn read() -> BooleanGrid {
    BooleanGrid::new(
        &include_str!("input.txt")
            .lines()
            .map(|l| l.bytes().map(|b| b == b'#').collect())
            .collect::<Vec<_>>(),
    )
}

struct BooleanGrid {
    flat: Vec<bool>,
    rows: usize,
    cols: usize,
}

impl BooleanGrid {
    fn new(matrix: &[Vec<bool>]) -> Self {
        Self {
            flat: matrix.into_iter().flatten().copied().collect(),
            rows: matrix.len(),
            cols: matrix[0].len(),
        }
    }
    fn max_offset(&self, (i, j): Pos) -> usize {
        (self.rows - i).min(self.cols - j)
    }
}

fn count_squares(
    (grid, (i, j), o, rotate_until): (&BooleanGrid, Pos, usize, usize),
) -> impl Iterator<Item = [Pos; 4]> {
    (0..=rotate_until)
        .map(move |r| [(i, j + r), (i + r, j + o), (i + o, j + o - r), (i + o - r, j)])
        .filter(move |c| c.iter().all(|&p| grid[p]))
}

type Pos = (usize, usize);
impl std::ops::Index<Pos> for BooleanGrid {
    type Output = bool;
    fn index(&self, (i, j): Pos) -> &bool {
        self.flat
            .get(i * self.cols + j)
            .filter(|_| j < self.cols)
            .unwrap_or(&false)
    }
}
