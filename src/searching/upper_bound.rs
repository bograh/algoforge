//! Upper bound.

/// Returns the first index whose element is greater than `target`.
pub fn upper_bound<T: Ord>(data: &[T], target: &T) -> usize {
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if data[mid] <= *target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}
