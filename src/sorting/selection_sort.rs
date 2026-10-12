//! Selection sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by repeatedly selecting the minimum.
pub fn selection_sort<T: Ord>(data: &mut [T]) {
    selection_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using selection sort.
pub fn selection_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    for start in 0..n {
        let mut min = start;
        for i in (start + 1)..n {
            if compare(&data[i], &data[min]) == Ordering::Less {
                min = i;
            }
        }
        if min != start {
            data.swap(start, min);
        }
    }
}
