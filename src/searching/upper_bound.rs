//! Upper bound.

/// Returns the first index for which `after` is true, assuming `after` is false
/// for a prefix of the slice and true for the rest.
pub fn upper_bound_by<T, F>(data: &[T], mut after: F) -> usize
where
    F: FnMut(&T) -> bool,
{
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if after(&data[mid]) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

/// Returns the first index whose element is greater than `target`.
pub fn upper_bound<T: Ord>(data: &[T], target: &T) -> usize {
    upper_bound_by(data, |x| x > target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_after_duplicates() {
        let v = [1, 2, 2, 2, 5];
        assert_eq!(upper_bound(&v, &2), 4);
        assert_eq!(upper_bound(&v, &5), 5);
    }

    #[test]
    fn values_outside_the_range() {
        let v = [10, 20, 30];
        assert_eq!(upper_bound(&v, &5), 0);
        assert_eq!(upper_bound(&v, &35), 3);
    }

    #[test]
    fn missing_value_between_elements() {
        let v = [10, 20, 30];
        assert_eq!(upper_bound(&v, &25), 2);
    }

    #[test]
    fn empty_slice_gives_zero() {
        let empty: [i32; 0] = [];
        assert_eq!(upper_bound(&empty, &1), 0);
    }
    #[test]
    fn predicate_variant_matches_plain_version() {
        let v = [1, 4, 4, 9];
        assert_eq!(upper_bound_by(&v, |x| *x > 4), upper_bound(&v, &4));
        assert_eq!(upper_bound_by(&v, |x| *x > 0), 0);
    }
}
