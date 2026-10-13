//! Binary search on the answer.

/// Returns the smallest `x` in `lo..=hi` for which `pred` is true. `pred` must be
/// false for a prefix of the range and true afterwards.
pub fn min_satisfying<F>(lo: u64, hi: u64, mut pred: F) -> Option<u64>
where
    F: FnMut(u64) -> bool,
{
    if lo > hi || !pred(hi) {
        return None;
    }
    let (mut lo, mut hi) = (lo, hi);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if pred(mid) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Some(lo)
}

/// Returns the largest `x` in `lo..=hi` for which `pred` is true. `pred` must be
/// true for a prefix of the range and false afterwards.
pub fn max_satisfying<F>(lo: u64, hi: u64, mut pred: F) -> Option<u64>
where
    F: FnMut(u64) -> bool,
{
    if lo > hi || !pred(lo) {
        return None;
    }
    let (mut lo, mut hi) = (lo, hi);
    while lo < hi {
        // Round up so that the loop always makes progress when lo + 1 == hi.
        let mid = lo + (hi - lo) / 2 + 1;
        if pred(mid) {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    Some(lo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_square_root_by_predicate() {
        // Smallest x whose square is at least 500 is 23.
        assert_eq!(min_satisfying(0, 1000, |x| x * x >= 500), Some(23));
        assert_eq!(min_satisfying(0, 1000, |x| x * x >= 529), Some(23));
        assert_eq!(min_satisfying(0, 1000, |x| x * x >= 530), Some(24));
    }

    #[test]
    fn boundaries_of_the_range() {
        assert_eq!(min_satisfying(5, 9, |_| true), Some(5));
        assert_eq!(min_satisfying(5, 9, |x| x >= 9), Some(9));
        assert_eq!(min_satisfying(5, 9, |x| x > 9), None);
    }

    #[test]
    fn empty_range_returns_none() {
        assert_eq!(min_satisfying(10, 3, |_| true), None);
    }

    #[test]
    fn full_u64_range_does_not_overflow() {
        assert_eq!(
            min_satisfying(0, u64::MAX, |x| x >= u64::MAX / 3),
            Some(u64::MAX / 3)
        );
    }
    #[test]
    fn max_satisfying_finds_the_last_true_value() {
        // Largest x whose square is at most 50 is 7.
        assert_eq!(max_satisfying(0, 100, |x| x * x <= 50), Some(7));
        assert_eq!(max_satisfying(0, 100, |x| x * x <= 49), Some(7));
        assert_eq!(max_satisfying(0, 100, |_| true), Some(100));
        assert_eq!(max_satisfying(0, 100, |x| x == 0), Some(0));
        assert_eq!(max_satisfying(1, 100, |_| false), None);
    }
}
