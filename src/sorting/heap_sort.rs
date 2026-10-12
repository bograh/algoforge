//! Heap sort.

/// Sorts a slice in ascending order by building and draining a max-heap.
pub fn heap_sort<T: Ord>(data: &mut [T]) {
    heap_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using heap sort.
pub fn heap_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
