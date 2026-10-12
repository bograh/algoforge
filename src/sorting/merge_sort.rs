//! Merge sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order using top-down merge sort.
pub fn merge_sort<T: Ord + Clone>(data: &mut [T]) {
    merge_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using top-down merge sort.
pub fn merge_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    merge_sort_rec(data, &mut compare);
}

/// Recursive worker that shares one comparator across every level of the split.
fn merge_sort_rec<T, F>(data: &mut [T], compare: &mut F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < 2 {
        return;
    }
    let mid = n / 2;
    merge_sort_rec(&mut data[..mid], compare);
    merge_sort_rec(&mut data[mid..], compare);

    let mut merged = Vec::with_capacity(n);
    let (mut left, mut right) = (0, mid);
    while left < mid && right < n {
        // Take from the right only when it is strictly smaller, which keeps the sort stable.
        if compare(&data[right], &data[left]) == Ordering::Less {
            merged.push(data[right].clone());
            right += 1;
        } else {
            merged.push(data[left].clone());
            left += 1;
        }
    }
    merged.extend_from_slice(&data[left..mid]);
    merged.extend_from_slice(&data[right..]);
    data.clone_from_slice(&merged);
}
