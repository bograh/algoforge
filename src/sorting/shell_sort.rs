//! Shell sort.

/// Sorts a slice in ascending order using Shell sort with halving gaps.
pub fn shell_sort<T: Ord>(data: &mut [T]) {
    shell_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using Shell sort.
pub fn shell_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
