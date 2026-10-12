//! Shell sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order using Shell sort with halving gaps.
pub fn shell_sort<T: Ord>(data: &mut [T]) {
    shell_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using Shell sort.
pub fn shell_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let mut gap = data.len() / 2;
    while gap > 0 {
        for i in gap..data.len() {
            let mut j = i;
            while j >= gap && compare(&data[j - gap], &data[j]) == Ordering::Greater {
                data.swap(j - gap, j);
                j -= gap;
            }
        }
        gap /= 2;
    }
}
