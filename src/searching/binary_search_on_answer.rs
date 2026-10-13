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
