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
