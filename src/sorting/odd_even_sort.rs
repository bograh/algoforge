//! Odd-even sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by alternating compare-swaps on even and odd pairs.
pub fn odd_even_sort<T: Ord>(data: &mut [T]) {
    odd_even_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using odd-even sort.
pub fn odd_even_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut sorted = false;
    while !sorted {
        sorted = true;
        // Phase 0 compares pairs starting at even indices, phase 1 at odd indices.
        for start in 0..2 {
            let mut i = start;
            while i + 1 < n {
                if compare(&data[i], &data[i + 1]) == Ordering::Greater {
                    data.swap(i, i + 1);
                    sorted = false;
                }
                i += 2;
            }
        }
    }
}
