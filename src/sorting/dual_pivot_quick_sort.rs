//! Dual-pivot quicksort.

/// Sorts a slice in ascending order using dual-pivot quicksort.
pub fn dual_pivot_quick_sort<T: Ord>(data: &mut [T]) {
    dual_pivot_quick_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using dual-pivot quicksort.
pub fn dual_pivot_quick_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
