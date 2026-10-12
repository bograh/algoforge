//! 0/1 knapsack.

/// Returns the maximum total value of items whose total weight fits in `capacity`.
///
/// Each item is `(weight, value)` and may be taken at most once.
pub fn knapsack_01(items: &[(usize, u64)], capacity: usize) -> u64 {
    // best[w] = best value found so far with total weight at most w.
    let mut best = vec![0u64; capacity + 1];
    for &(weight, value) in items {
        if weight > capacity {
            continue;
        }
        // Walk backwards so each item is counted at most once per row.
        for w in (weight..=capacity).rev() {
            best[w] = best[w].max(best[w - weight].saturating_add(value));
        }
    }
    best[capacity]
}

/// Like [`knapsack_01`], but also returns the indices of the chosen items in ascending order.
pub fn knapsack_01_selection(_items: &[(usize, u64)], _capacity: usize) -> (u64, Vec<usize>) {
    todo!()
}
