//! Bubble sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order using bubble sort.
pub fn bubble_sort<T: Ord>(data: &mut [T]) {
    bubble_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using bubble sort.
pub fn bubble_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    for pass in 0..n {
        let mut swapped = false;
        for i in 1..n - pass {
            if compare(&data[i - 1], &data[i]) == Ordering::Greater {
                data.swap(i - 1, i);
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }
}
