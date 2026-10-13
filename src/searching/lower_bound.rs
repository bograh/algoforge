//! Lower bound.
//!
//! Finds the first position where a value could be inserted without breaking the
//! sorted order while staying before every equal element. It is a binary search
//! on the predicate "element is less than target", which is true for a prefix of
//! a sorted slice.
//!
//! - Time: O(log n)
//! - Space: O(1)
/// Returns the first index for which `before` is false, assuming `before` is
/// true for a prefix of the slice and false for the rest.
///
/// # Examples
///
/// ```
/// use algoforge::searching::lower_bound::lower_bound_by;
///
/// let v = [1.5, 2.5, 4.0];
/// assert_eq!(lower_bound_by(&v, |x| *x < 3.0), 2);
/// ```
pub fn lower_bound_by<T, F>(data: &[T], mut before: F) -> usize
where
    F: FnMut(&T) -> bool,
{
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if before(&data[mid]) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Returns the first index whose element is not less than `target`.
///
/// # Examples
///
/// ```
/// use algoforge::searching::lower_bound::lower_bound;
///
/// let v = [1, 2, 2, 2, 5];
/// assert_eq!(lower_bound(&v, &2), 1);
/// assert_eq!(lower_bound(&v, &3), 4);
/// ```
pub fn lower_bound<T: Ord>(data: &[T], target: &T) -> usize {
    lower_bound_by(data, |x| x < target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insertion_point_before_duplicates() {
        let v = [1, 2, 2, 2, 5];
        assert_eq!(lower_bound(&v, &2), 1);
        assert_eq!(lower_bound(&v, &5), 4);
    }

    #[test]
    fn values_outside_the_range() {
        let v = [10, 20, 30];
        assert_eq!(lower_bound(&v, &5), 0);
        assert_eq!(lower_bound(&v, &35), 3);
    }

    #[test]
    fn missing_value_between_elements() {
        let v = [10, 20, 30];
        assert_eq!(lower_bound(&v, &25), 2);
    }

    #[test]
    fn empty_slice_gives_zero() {
        let empty: [i32; 0] = [];
        assert_eq!(lower_bound(&empty, &1), 0);
    }
    #[test]
    fn predicate_variant_matches_plain_version() {
        let v = [1, 4, 4, 9];
        assert_eq!(lower_bound_by(&v, |x| *x < 4), lower_bound(&v, &4));
        assert_eq!(lower_bound_by(&v, |x| *x < 10), 4);
    }
}
