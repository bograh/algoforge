//! Find peak element.

/// Returns the index of a peak: an element greater than its left neighbour and not
/// less than its right neighbour. Returns `None` for empty input.
pub fn find_peak<T: Ord>(data: &[T]) -> Option<usize> {
    if data.is_empty() {
        return None;
    }
    let mut lo = 0;
    let mut hi = data.len() - 1;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        // Rising slope: a peak exists strictly to the right of mid.
        // Otherwise a peak exists at mid or to its left.
        if data[mid] < data[mid + 1] {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Some(lo)
}
