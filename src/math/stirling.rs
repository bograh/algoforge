//! Stirling numbers of the second kind.

/// Returns `S(n, k)`, the number of ways to partition `n` items into `k` non-empty sets.
///
/// Uses `S(i, j) = j * S(i - 1, j) + S(i - 1, j - 1)`, keeping one row of the table.
pub fn stirling2(n: usize, k: usize) -> Option<u64> {
    // row[j] holds S(i, j) for the current i.
    let mut row = vec![0u64; n + 1];
    row[0] = 1;
    for i in 1..=n {
        for j in (1..=i).rev() {
            row[j] = j as u64 * row[j] + row[j - 1];
        }
        row[0] = 0;
    }
    row.get(k).copied()
}
