//! Selection sort.

/// Sorts a slice in ascending order by repeatedly selecting the minimum.
pub fn selection_sort<T: Ord>(data: &mut [T]) {
    selection_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using selection sort.
pub fn selection_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
