//! Bitonic sort.

/// Sorts a slice in ascending order with a bitonic sorting network.
pub fn bitonic_sort<T: Ord + Clone>(data: &mut [T]) {
    bitonic_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using bitonic sort.
pub fn bitonic_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
