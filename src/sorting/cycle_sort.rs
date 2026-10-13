//! Cycle sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by rotating each element straight into its final place.
pub fn cycle_sort<T: Ord>(data: &mut [T]) {
    cycle_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using cycle sort.
pub fn cycle_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < 2 {
        return;
    }
    for cycle_start in 0..n - 1 {
        loop {
            // The element at cycle_start belongs at the position equal to the number
            // of smaller elements in the rest of the slice, after its own position.
            let mut pos = cycle_start;
            for i in (cycle_start + 1)..n {
                if compare(&data[i], &data[cycle_start]) == Ordering::Less {
                    pos += 1;
                }
            }
            if pos == cycle_start {
                break;
            }
            // Step past duplicates so equal elements keep their relative places.
            while pos < n && compare(&data[cycle_start], &data[pos]) == Ordering::Equal {
                pos += 1;
            }
            data.swap(cycle_start, pos);
        }
    }
}
