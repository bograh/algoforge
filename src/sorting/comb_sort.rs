//! Comb sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by comparing elements a shrinking gap apart.
pub fn comb_sort<T: Ord>(data: &mut [T]) {
    comb_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using comb sort.
pub fn comb_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut gap = n;
    let mut swapped = true;
    while gap > 1 || swapped {
        gap = (gap * 10 / 13).max(1);
        swapped = false;
        for i in 0..n.saturating_sub(gap) {
            if compare(&data[i], &data[i + gap]) == Ordering::Greater {
                data.swap(i, i + gap);
                swapped = true;
            }
        }
    }
}
