//! Cycle sort.

/// Sorts a slice in ascending order by rotating each element straight into its final place.
pub fn cycle_sort<T: Ord>(data: &mut [T]) {
    cycle_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using cycle sort.
pub fn cycle_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
