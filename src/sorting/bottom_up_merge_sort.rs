//! Bottom-up merge sort.

/// Sorts a slice in ascending order by merging runs of doubling width.
pub fn bottom_up_merge_sort<T: Ord + Clone>(data: &mut [T]) {
    bottom_up_merge_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using bottom-up merge sort.
pub fn bottom_up_merge_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
