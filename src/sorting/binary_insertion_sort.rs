//! Binary insertion sort.

/// Sorts a slice in ascending order, finding each insertion point by binary search.
pub fn binary_insertion_sort<T: Ord>(data: &mut [T]) {
    binary_insertion_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using binary insertion sort.
pub fn binary_insertion_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
