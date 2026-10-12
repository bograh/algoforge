//! Merge sort.

/// Sorts a slice in ascending order using top-down merge sort.
pub fn merge_sort<T: Ord + Clone>(data: &mut [T]) {
    merge_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using top-down merge sort.
pub fn merge_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
