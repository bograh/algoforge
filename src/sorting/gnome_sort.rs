//! Gnome sort.

/// Sorts a slice in ascending order by stepping forward and swapping backward when out of order.
pub fn gnome_sort<T: Ord>(data: &mut [T]) {
    gnome_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using gnome sort.
pub fn gnome_sort_by<T, F>(_data: &mut [T], _compare: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}
