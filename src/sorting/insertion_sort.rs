//! Insertion sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by inserting each element into a sorted prefix.
pub fn insertion_sort<T: Ord>(data: &mut [T]) {
    insertion_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using insertion sort.
pub fn insertion_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    for i in 1..data.len() {
        let mut j = i;
        while j > 0 && compare(&data[j - 1], &data[j]) == Ordering::Greater {
            data.swap(j - 1, j);
            j -= 1;
        }
    }
}
