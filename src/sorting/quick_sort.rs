//! Quicksort.

/// Sorts a slice in ascending order using quicksort.
pub fn quick_sort<T: Ord>(data: &mut [T]) {
    quick_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using quicksort.
pub fn quick_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
