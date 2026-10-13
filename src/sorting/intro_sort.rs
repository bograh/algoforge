//! Introspective sort.

/// Sorts a slice in ascending order with introsort: quicksort that falls back to heap sort.
pub fn intro_sort<T: Ord>(data: &mut [T]) {
    intro_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using introsort.
pub fn intro_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
