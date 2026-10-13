//! Count occurrences.

/// Returns how many elements of the sorted slice `data` equal `target`.
pub fn count_occurrences<T: Ord>(data: &[T], target: &T) -> usize {
    let start = first_where(data, |x| x < target);
    let end = first_where(data, |x| x <= target);
    end - start
}

/// Returns the first index for which `before` is false. `before` must be true on a
/// prefix of the slice and false on the rest.
fn first_where<T, F>(data: &[T], before: F) -> usize
where
    F: Fn(&T) -> bool,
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
