//! Linear search.

/// Returns the index of the first element equal to `target`, if any.
pub fn linear_search<T: PartialEq>(data: &[T], target: &T) -> Option<usize> {
    data.iter().position(|x| x == target)
}
