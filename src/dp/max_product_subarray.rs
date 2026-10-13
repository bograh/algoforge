//! Maximum product subarray.

/// Returns the largest product of a non-empty contiguous run of `values`.
pub fn max_product_subarray(values: &[i64]) -> Option<i64> {
    let (&first, rest) = values.split_first()?;
    // Track the largest and smallest products of subarrays ending here: a negative
    // value turns the smallest product into the largest one, and vice versa.
    let mut max_here = first;
    let mut min_here = first;
    let mut best = first;
    for &value in rest {
        let scaled_max = max_here * value;
        let scaled_min = min_here * value;
        max_here = scaled_max.max(scaled_min).max(value);
        min_here = scaled_max.min(scaled_min).min(value);
        best = best.max(max_here);
    }
    Some(best)
}
