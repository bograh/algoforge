//! Maximal square.

/// Returns the area of the largest square made only of `true` cells in `grid`.
///
/// Every row of `grid` is expected to have the same length.
pub fn maximal_square_area(grid: &[Vec<bool>]) -> usize {
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);
    // side[i][j] is the side of the largest all-true square whose bottom-right corner is (i, j).
    let mut side = vec![vec![0usize; cols]; rows];
    let mut best = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell {
                let up = if i > 0 { side[i - 1][j] } else { 0 };
                let left = if j > 0 { side[i][j - 1] } else { 0 };
                let diag = if i > 0 && j > 0 {
                    side[i - 1][j - 1]
                } else {
                    0
                };
                side[i][j] = 1 + up.min(left).min(diag);
                best = best.max(side[i][j]);
            }
        }
    }
    best * best
}
