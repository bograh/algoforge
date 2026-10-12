//! Insertion sort.

/// Sorts a slice in ascending order by inserting each element into a sorted prefix.
pub fn insertion_sort<T: Ord>(data: &mut [T]) {
    insertion_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using insertion sort.
pub fn insertion_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
