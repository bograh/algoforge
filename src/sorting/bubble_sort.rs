//! Bubble sort.

/// Sorts a slice in ascending order using bubble sort.
pub fn bubble_sort<T: Ord>(data: &mut [T]) {
    bubble_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using bubble sort.
pub fn bubble_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
