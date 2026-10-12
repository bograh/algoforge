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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_cell_costs_itself() {
        assert_eq!(min_path_sum(&[vec![5]]), Some(5));
    }

    #[test]
    fn single_row_and_column_are_summed() {
        assert_eq!(min_path_sum(&[vec![1, 2, 3]]), Some(6));
        assert_eq!(min_path_sum(&[vec![1], vec![2], vec![3]]), Some(6));
    }

    #[test]
    fn empty_or_ragged_grids_are_rejected() {
        assert_eq!(min_path_sum(&[]), None);
        assert_eq!(min_path_sum(&[vec![]]), None);
        assert_eq!(min_path_sum(&[vec![1, 2], vec![3]]), None);
    }

    #[test]
    fn finds_cheapest_path_through_grid() {
        // Right, right, down, down is 1 + 3 + 1 + 1 + 1 = 7; the cheapest path.
        let grid = vec![vec![1, 3, 1], vec![1, 5, 1], vec![4, 2, 1]];
        assert_eq!(min_path_sum(&grid), Some(7));
    }

    #[test]
    fn prefers_cheaper_detour() {
        let grid = vec![vec![1, 100], vec![1, 1]];
        assert_eq!(min_path_sum(&grid), Some(3));
    }
}
