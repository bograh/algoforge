//! Pancake sort.

/// Sorts a slice in ascending order using only prefix reversals ("flips").
pub fn pancake_sort<T: Ord>(data: &mut [T]) {
    pancake_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using pancake sort.
pub fn pancake_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
