//! Exponential search.

use std::cmp::Ordering;

/// Returns the index of an element equal to `target` in a slice sorted ascending.
pub fn exponential_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    let n = data.len();
    if n == 0 {
        return None;
    }
    // Double the probe until it reaches an element that is not less than target.
    let mut bound = 1;
    while bound < n && data[bound] < *target {
        bound *= 2;
    }
    // Index bound / 2 was already below target, so any match is in this window.
    let mut lo = bound / 2;
    let mut hi = bound.min(n - 1) + 1;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match data[mid].cmp(target) {
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid,
            Ordering::Equal => return Some(mid),
        }
    }
    None
}
