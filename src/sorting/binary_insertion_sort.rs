//! Binary insertion sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order, finding each insertion point by binary search.
pub fn binary_insertion_sort<T: Ord>(data: &mut [T]) {
    binary_insertion_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using binary insertion sort.
pub fn binary_insertion_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    for i in 1..data.len() {
        // Find the first position in data[..i] whose element is greater than data[i].
        // Searching only the right-hand side of equal keys keeps the sort stable.
        let (mut lo, mut hi) = (0, i);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if compare(&data[mid], &data[i]) == Ordering::Greater {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        data[lo..=i].rotate_right(1);
    }
}
