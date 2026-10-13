//! Unique paths.

/// Returns the number of right/down routes from the top-left to the bottom-right
/// cell of a `rows` by `cols` grid, or `None` if the count overflows `u64`.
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
}
