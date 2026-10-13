//! Stooge sort.

/// Sorts a slice in ascending order by recursively sorting overlapping two-thirds.
pub fn stooge_sort<T: Ord>(data: &mut [T]) {
    stooge_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using stooge sort.
pub fn stooge_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
