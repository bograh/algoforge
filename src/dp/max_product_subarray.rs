//! Maximum product subarray.
//!
//! A plain running maximum is not enough here, because two negative numbers
//! multiply into a large positive one. The scan therefore keeps both the largest
//! and the smallest product of subarrays ending at the current position. Each
//! new value can flip the two, so both are recomputed from the same pair of
//! candidates before the best answer is updated.
//!
//! - Time: O(n)
//! - Space: O(1)
//! - Empty input yields `None`
//! - Products use checked multiplication, so overflow yields `None`

/// Returns the largest product of a non-empty contiguous run of `values`.
///
/// Returns `None` for empty input, or if an intermediate product overflows `i64`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::max_product_subarray::max_product_subarray;
///
/// assert_eq!(max_product_subarray(&[2, 3, -2, 4]), Some(6));
/// assert_eq!(max_product_subarray(&[-2, 3, -4]), Some(24));
/// assert_eq!(max_product_subarray(&[]), None);
/// ```
pub fn max_product_subarray(values: &[i64]) -> Option<i64> {
    let (&first, rest) = values.split_first()?;
    // Track the largest and smallest products of subarrays ending here: a negative
    // value turns the smallest product into the largest one, and vice versa.
    let mut max_here = first;
    let mut min_here = first;
    let mut best = first;
    for &value in rest {
        let scaled_max = max_here.checked_mul(value)?;
        let scaled_min = min_here.checked_mul(value)?;
        max_here = scaled_max.max(scaled_min).max(value);
        min_here = scaled_max.min(scaled_min).min(value);
        best = best.max(max_here);
    }
    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_has_no_product() {
        assert_eq!(max_product_subarray(&[]), None);
    }

    #[test]
    fn lone_negative_and_zero() {
        assert_eq!(max_product_subarray(&[-2]), Some(-2));
        assert_eq!(max_product_subarray(&[0, 2]), Some(2));
        assert_eq!(max_product_subarray(&[-2, 0, -1]), Some(0));
    }

    #[test]
    fn mixed_signs() {
        assert_eq!(max_product_subarray(&[2, 3, -2, 4]), Some(6));
        assert_eq!(max_product_subarray(&[-2, 3, -4]), Some(24));
    }

    #[test]
    fn two_negatives_multiply_positive() {
        assert_eq!(max_product_subarray(&[-2, -3, -4]), Some(12));
    }

    #[test]
    fn all_positive_multiplies_everything() {
        assert_eq!(max_product_subarray(&[1, 2, 3, 4]), Some(24));
    }

    #[test]
    fn overflow_is_reported() {
        assert_eq!(max_product_subarray(&[i64::MAX, 2]), None);
        assert_eq!(max_product_subarray(&[i64::MAX, -1]), Some(i64::MAX));
    }
}
