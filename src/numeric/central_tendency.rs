//! Central tendency: mean, median and mode.

/// Returns the arithmetic mean, or `None` for an empty slice.
pub fn mean(_data: &[f64]) -> Option<f64> {
    todo!()
}

/// Returns the median, or `None` for an empty slice.
pub fn median(_data: &[f64]) -> Option<f64> {
    todo!()
}

/// Returns the most frequent value, or `None` for an empty slice.
///
/// Ties are broken by taking the smallest value.
pub fn mode<T: Ord + Clone>(_data: &[T]) -> Option<T> {
    todo!()
}
