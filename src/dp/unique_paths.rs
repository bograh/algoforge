//! Unique paths.
//!
//! A robot starts at the top-left of a grid and may only step right or down.
//! Each cell is reached either from the cell above or from the cell to its left,
//! so the count for a cell is the sum of those two. Processing one row at a time
//! and overwriting a single vector of counts keeps the space at O(cols). With
//! obstacles, a blocked cell simply has zero routes, which removes it from every
//! later sum.
//!
//! - Time: O(rows * cols)
//! - Space: O(cols)
//! - Counts use checked addition; a count that exceeds `u64` yields `None`

/// Returns the number of right/down routes from the top-left to the bottom-right
/// cell of a `rows` by `cols` grid, or `None` if the count overflows `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::unique_paths::unique_paths;
///
/// assert_eq!(unique_paths(3, 7), Some(28));
/// assert_eq!(unique_paths(0, 4), Some(0));
/// ```
pub fn unique_paths(rows: usize, cols: usize) -> Option<u64> {
    if rows == 0 || cols == 0 {
        return Some(0);
    }
    // ways[c] holds the number of routes to column `c` of the row being built.
    let mut ways = vec![1u64; cols];
    for _ in 1..rows {
        for c in 1..cols {
            // A cell is reached from above (already in `ways[c]`) or from the left.
            ways[c] = ways[c].checked_add(ways[c - 1])?;
        }
    }
    Some(ways[cols - 1])
}

/// Counts right/down routes through a grid where `true` marks a blocked cell.
///
/// Returns `Some(0)` for an empty grid or a blocked start or finish, and `None` if
/// the rows do not all have the same length or the count overflows `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::unique_paths::unique_paths_with_obstacles;
///
/// let grid = vec![
///     vec![false, false, false],
///     vec![false, true, false],
///     vec![false, false, false],
/// ];
/// assert_eq!(unique_paths_with_obstacles(&grid), Some(2));
/// ```
pub fn unique_paths_with_obstacles(grid: &[Vec<bool>]) -> Option<u64> {
    let cols = grid.first().map_or(0, Vec::len);
    if grid.iter().any(|row| row.len() != cols) {
        return None;
    }
    if cols == 0 {
        return Some(0);
    }
    // ways[c] holds the routes to column `c` of the row processed so far.
    let mut ways = vec![0u64; cols];
    for (r, row) in grid.iter().enumerate() {
        for (c, &blocked) in row.iter().enumerate() {
            if blocked {
                ways[c] = 0;
            } else if r == 0 && c == 0 {
                ways[c] = 1;
            } else if c > 0 {
                ways[c] = ways[c].checked_add(ways[c - 1])?;
            }
        }
    }
    Some(ways[cols - 1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn degenerate_grids() {
        assert_eq!(unique_paths(0, 5), Some(0));
        assert_eq!(unique_paths(4, 0), Some(0));
        assert_eq!(unique_paths(1, 1), Some(1));
        assert_eq!(unique_paths(1, 9), Some(1));
        assert_eq!(unique_paths(9, 1), Some(1));
    }

    #[test]
    fn classic_three_by_seven() {
        assert_eq!(unique_paths(3, 7), Some(28));
        assert_eq!(unique_paths(7, 3), Some(28));
    }

    #[test]
    fn two_by_two_has_two_routes() {
        assert_eq!(unique_paths(2, 2), Some(2));
    }

    #[test]
    fn square_grids_match_central_binomials() {
        // Paths across an n x n grid are C(2(n - 1), n - 1).
        assert_eq!(unique_paths(5, 5), Some(70));
        assert_eq!(unique_paths(10, 10), Some(48620));
    }

    #[test]
    fn overflow_returns_none() {
        assert_eq!(unique_paths(100, 100), None);
    }

    #[test]
    fn obstacle_in_the_middle_removes_routes() {
        let grid = vec![
            vec![false, false, false],
            vec![false, true, false],
            vec![false, false, false],
        ];
        assert_eq!(unique_paths_with_obstacles(&grid), Some(2));
    }

    #[test]
    fn blocked_start_or_finish_gives_zero() {
        let blocked_start = vec![vec![true, false], vec![false, false]];
        let blocked_finish = vec![vec![false, false], vec![false, true]];
        assert_eq!(unique_paths_with_obstacles(&blocked_start), Some(0));
        assert_eq!(unique_paths_with_obstacles(&blocked_finish), Some(0));
    }

    #[test]
    fn obstacle_grid_without_blocks_matches_plain_count() {
        let grid = vec![vec![false; 7]; 3];
        assert_eq!(unique_paths_with_obstacles(&grid), Some(28));
    }

    #[test]
    fn empty_and_ragged_obstacle_grids() {
        assert_eq!(unique_paths_with_obstacles(&[]), Some(0));
        let ragged = vec![vec![false, false], vec![false]];
        assert_eq!(unique_paths_with_obstacles(&ragged), None);
    }
}
