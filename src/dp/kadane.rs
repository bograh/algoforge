//! Kadane's maximum subarray sum.
//!
//! Scans the slice once while keeping two numbers: the best sum of a subarray
//! that ends at the current position, and the best sum seen anywhere so far.
//! At each element the running subarray either grows to include the element or
//! restarts at the element, whichever sum is larger.
//!
//! - Time: O(n)
//! - Space: O(1)
//! - Empty input has no non-empty subarray and yields `None`
//! - Running sums use checked addition, so overflow yields `None`

/// Returns the largest sum of a non-empty contiguous run of `values`.
///
/// Returns `None` for empty input, or if an intermediate running sum overflows `i64`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::kadane::max_subarray_sum;
///
/// assert_eq!(max_subarray_sum(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), Some(6));
/// assert_eq!(max_subarray_sum(&[]), None);
/// ```
pub fn max_subarray_sum(values: &[i64]) -> Option<i64> {
    let (&first, rest) = values.split_first()?;
    // `current` is the best sum of a subarray ending at the current position.
    let mut current = first;
    let mut best = first;
    for &value in rest {
        // Either extend the running subarray or restart it at `value`.
        current = current.checked_add(value)?.max(value);
        best = best.max(current);
    }
    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_has_no_subarray() {
        assert_eq!(max_subarray_sum(&[]), None);
    }

    #[test]
    fn single_element() {
        assert_eq!(max_subarray_sum(&[-3]), Some(-3));
        assert_eq!(max_subarray_sum(&[7]), Some(7));
    }

    #[test]
    fn all_negative_picks_least_negative() {
        assert_eq!(max_subarray_sum(&[-5, -2, -8]), Some(-2));
    }

    #[test]
    fn mixed_signs() {
        assert_eq!(max_subarray_sum(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), Some(6));
        assert_eq!(max_subarray_sum(&[5, -9, 6, -2, 3]), Some(7));
    }

    #[test]
    fn all_positive_takes_everything() {
        assert_eq!(max_subarray_sum(&[1, 2, 3, 4]), Some(10));
    }

    #[test]
    fn overflow_is_reported() {
        assert_eq!(max_subarray_sum(&[i64::MAX, 1]), None);
        assert_eq!(max_subarray_sum(&[i64::MAX]), Some(i64::MAX));
        assert_eq!(max_subarray_sum(&[i64::MAX, -1]), Some(i64::MAX));
    }
}
