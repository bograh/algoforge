//! Unbounded knapsack.

/// Returns the maximum total value of any multiset of items whose weight fits in `capacity`.
///
/// Each item is `(weight, value)` and may be used any number of times.
pub fn unbounded_knapsack(items: &[(usize, u64)], capacity: usize) -> u64 {
    // best[w] = best value with total weight at most w.
    let mut best = vec![0u64; capacity + 1];
    for &(weight, value) in items {
        if weight == 0 {
            continue;
        }
        // Forward sweep: best[w - weight] may already include this item.
        for w in weight..=capacity {
            best[w] = best[w].max(best[w - weight].saturating_add(value));
        }
    }
    best[capacity]
}

/// Like [`unbounded_knapsack`], but also returns how many copies of each item are used.
pub fn unbounded_knapsack_counts(_items: &[(usize, u64)], _capacity: usize) -> (u64, Vec<usize>) {
    todo!()
}
