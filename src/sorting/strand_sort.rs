//! Strand sort.

/// Sorts a slice in ascending order by peeling off sorted strands and merging them.
pub fn strand_sort<T: Ord + Clone>(data: &mut [T]) {
    strand_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using strand sort.
pub fn strand_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
