//! Quicksort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order using quicksort.
pub fn quick_sort<T: Ord>(data: &mut [T]) {
    quick_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using quicksort.
pub fn quick_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    quick_sort_rec(data, &mut compare);
}

/// Recursive worker that shares one comparator across every level of the split.
fn quick_sort_rec<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    if data.len() < 2 {
        return;
    }
    let p = partition(data, compare);
    let (left, right) = data.split_at_mut(p);
    quick_sort_rec(left, compare);
    quick_sort_rec(&mut right[1..], compare);
}

/// Lomuto partition using the last element as pivot. Returns the pivot's final index.
fn partition<T, F>(data: &mut [T], compare: &mut F) -> usize
where
    F: FnMut(&T, &T) -> Ordering,
{
    let last = data.len() - 1;
    let mut store = 0;
    for i in 0..last {
        if compare(&data[i], &data[last]) == Ordering::Less {
            data.swap(i, store);
            store += 1;
        }
    }
    data.swap(store, last);
    store
}
