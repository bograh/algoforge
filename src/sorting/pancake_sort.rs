//! Pancake sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order using only prefix reversals ("flips").
pub fn pancake_sort<T: Ord>(data: &mut [T]) {
    pancake_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using pancake sort.
pub fn pancake_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let mut size = data.len();
    while size > 1 {
        let max_index = (1..size).fold(0, |best, i| {
            if compare(&data[i], &data[best]) == Ordering::Greater {
                i
            } else {
                best
            }
        });
        if max_index != size - 1 {
            // Flip the maximum to the front, then flip it down to the end of the unsorted part.
            if max_index != 0 {
                data[..=max_index].reverse();
            }
            data[..size].reverse();
        }
        size -= 1;
    }
}
