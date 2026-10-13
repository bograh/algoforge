//! Tim sort.

/// Sorts a slice in ascending order with a hybrid of insertion sort and merging.
pub fn tim_sort<T: Ord + Clone>(data: &mut [T]) {
    tim_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using Tim sort.
pub fn tim_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
