//! Minimum path sum.

/// Returns `(rows, cols)` for a non-empty rectangular grid.
fn dimensions(grid: &[Vec<u64>]) -> Option<(usize, usize)> {
    let cols = grid.first()?.len();
    if cols == 0 || grid.iter().any(|row| row.len() != cols) {
        return None;
    }
    Some((grid.len(), cols))
}

/// Returns the minimum total cost of a right-or-down path from the top-left to
/// the bottom-right cell, or `None` if the grid is empty or ragged.
pub fn min_path_sum(grid: &[Vec<u64>]) -> Option<u64> {
    let (_, cols) = dimensions(grid)?;
    // best[c] = cheapest cost to reach column c in the row being processed.
    let mut best = vec![0u64; cols];
    for (r, row) in grid.iter().enumerate() {
        for (c, &cost) in row.iter().enumerate() {
            let from = match (r, c) {
                (0, 0) => 0,
                (0, _) => best[c - 1],
                (_, 0) => best[0],
                _ => best[c].min(best[c - 1]),
            };
            best[c] = from.saturating_add(cost);
        }
    }
    best.last().copied()
}

/// Like [`min_path_sum`], but also returns the cells `(row, col)` of one cheapest path.
pub fn min_path_route(_grid: &[Vec<u64>]) -> Option<(u64, Vec<(usize, usize)>)> {
    todo!()
}
