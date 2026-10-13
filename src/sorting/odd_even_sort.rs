//! Odd-even sort.

/// Sorts a slice in ascending order by alternating compare-swaps on even and odd pairs.
pub fn odd_even_sort<T: Ord>(data: &mut [T]) {
    odd_even_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using odd-even sort.
pub fn odd_even_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
