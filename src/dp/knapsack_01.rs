//! 0/1 knapsack.

/// Returns the maximum total value of items whose total weight fits in `capacity`.
///
/// Each item is `(weight, value)` and may be taken at most once.
pub fn knapsack_01(_items: &[(usize, u64)], _capacity: usize) -> u64 {
    todo!()
}

/// Like [`knapsack_01`], but also returns the indices of the chosen items in ascending order.
pub fn knapsack_01_selection(_items: &[(usize, u64)], _capacity: usize) -> (u64, Vec<usize>) {
    todo!()
}
