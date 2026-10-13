//! Comb sort.

/// Sorts a slice in ascending order by comparing elements a shrinking gap apart.
pub fn comb_sort<T: Ord>(data: &mut [T]) {
    comb_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using comb sort.
pub fn comb_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
