//! Unbounded knapsack.

/// Returns the maximum total value of any multiset of items whose weight fits in `capacity`.
///
/// Each item is `(weight, value)` and may be used any number of times.
pub fn unbounded_knapsack(_items: &[(usize, u64)], _capacity: usize) -> u64 {
    todo!()
}

/// Like [`unbounded_knapsack`], but also returns how many copies of each item are used.
pub fn unbounded_knapsack_counts(_items: &[(usize, u64)], _capacity: usize) -> (u64, Vec<usize>) {
    todo!()
}
