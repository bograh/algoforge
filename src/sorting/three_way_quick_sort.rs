//! Three-way quicksort.

/// Sorts a slice in ascending order using three-way partitioning.
pub fn three_way_quick_sort<T: Ord>(data: &mut [T]) {
    three_way_quick_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using three-way quicksort.
pub fn three_way_quick_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
