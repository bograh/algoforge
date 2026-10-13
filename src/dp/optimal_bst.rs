//! Optimal binary search tree.

/// Returns the minimum expected search cost of a binary search tree over sorted keys.
///
/// `freq[i]` is the access frequency of the `i`-th key in sorted order. A key at depth
/// `d` (the root has depth 1) costs `d * freq`.
pub fn min_search_cost(freq: &[u64]) -> u64 {
    let n = freq.len();
    // prefix[i] is the sum of freq[..i], so a range sum is a subtraction.
    let mut prefix = vec![0u64; n + 1];
    for (i, f) in freq.iter().enumerate() {
        prefix[i + 1] = prefix[i] + f;
    }
    // cost[i][j] is the best cost for the keys in the half-open range i..j.
    let mut cost = vec![vec![0u64; n + 1]; n + 1];
    for len in 1..=n {
        for i in 0..=n - len {
            let j = i + len;
            // Try every key r in i..j as the root of this range.
            let best = (i..j)
                .map(|r| cost[i][r] + cost[r + 1][j])
                .min()
                .unwrap_or(0);
            // Every key in the range sits one level deeper under the root.
            cost[i][j] = best + prefix[j] - prefix[i];
        }
    }
    cost[0][n]
}
