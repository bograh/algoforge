//! Cocktail shaker sort.

/// Sorts a slice in ascending order by alternating forward and backward bubble passes.
pub fn cocktail_shaker_sort<T: Ord>(data: &mut [T]) {
    cocktail_shaker_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using cocktail shaker sort.
pub fn cocktail_shaker_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
