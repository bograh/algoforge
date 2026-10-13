//! Gnome sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by stepping forward and swapping backward when out of order.
pub fn gnome_sort<T: Ord>(data: &mut [T]) {
    gnome_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using gnome sort.
pub fn gnome_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut i = 1;
    while i < n {
        if compare(&data[i - 1], &data[i]) == Ordering::Greater {
            data.swap(i - 1, i);
            // Step back to re-check the element that just moved left.
            i = (i - 1).max(1);
        } else {
            i += 1;
        }
    }
}
