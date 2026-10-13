//! Kadane's maximum subarray sum.

/// Returns the largest sum of a non-empty contiguous run of `values`.
pub fn max_subarray_sum(values: &[i64]) -> Option<i64> {
    let (&first, rest) = values.split_first()?;
    // `current` is the best sum of a subarray ending at the current position.
    let mut current = first;
    let mut best = first;
    for &value in rest {
        // Either extend the running subarray or restart it at `value`.
        current = (current + value).max(value);
        best = best.max(current);
    }
    Some(best)
}
