//! Rotated binary search.

/// Searches a rotated sorted slice for `target`, assuming distinct values.
pub fn search_rotated<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if data[mid] == *target {
            return Some(mid);
        }
        if data[lo] <= data[mid] {
            // The left half [lo, mid] is sorted.
            if data[lo] <= *target && *target < data[mid] {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        } else {
            // The right half [mid, hi) is sorted.
            if data[mid] < *target && *target <= data[hi - 1] {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
    }
    None
}
