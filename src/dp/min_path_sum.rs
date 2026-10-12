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
    min_path_route(grid).map(|(cost, _)| cost)
}

/// Like [`min_path_sum`], but also returns the cells `(row, col)` of one cheapest path.
///
/// The full cost table is kept so the route can be traced back from the
/// bottom-right corner, always stepping to the cheaper of the up and left cells.
pub fn min_path_route(grid: &[Vec<u64>]) -> Option<(u64, Vec<(usize, usize)>)> {
    let (rows, cols) = dimensions(grid)?;
    // cost[r][c] = cheapest cost to reach cell (r, c) from the top-left.
    let mut cost = vec![vec![0u64; cols]; rows];
    for r in 0..rows {
        for c in 0..cols {
            let from = match (r, c) {
                (0, 0) => 0,
                (0, _) => cost[0][c - 1],
                (_, 0) => cost[r - 1][0],
                _ => cost[r - 1][c].min(cost[r][c - 1]),
            };
            cost[r][c] = from.saturating_add(grid[r][c]);
        }
    }

    let (mut r, mut c) = (rows - 1, cols - 1);
    let mut path = vec![(r, c)];
    while (r, c) != (0, 0) {
        let up_is_cheaper = r > 0 && (c == 0 || cost[r - 1][c] <= cost[r][c - 1]);
        if up_is_cheaper {
            r -= 1;
        } else {
            c -= 1;
        }
        path.push((r, c));
    }
    path.reverse();
    Some((cost[rows - 1][cols - 1], path))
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

    #[test]
    fn route_costs_match_its_cells() {
        let grid = vec![vec![1, 3, 1], vec![1, 5, 1], vec![4, 2, 1]];
        let (cost, path) = min_path_route(&grid).unwrap();
        assert_eq!(cost, 7);
        assert_eq!(path.first(), Some(&(0, 0)));
        assert_eq!(path.last(), Some(&(2, 2)));
        let sum: u64 = path.iter().map(|&(r, c)| grid[r][c]).sum();
        assert_eq!(sum, cost);
    }
}
