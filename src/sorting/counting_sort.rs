//! Counting sort.

/// Sorts a slice of `u32` values by counting occurrences of each value.
pub fn counting_sort(data: &mut [u32]) {
    let _ = data;
    todo!()
}

/// Stably sorts `data` by a key in `0..=max_key`, returning `None` if a key is out of range.
pub fn counting_sort_by_key<T: Clone, F>(_data: &mut [T], _max_key: usize, _key: F) -> Option<()>
where
    F: FnMut(&T) -> usize,
{
    todo!()
}
