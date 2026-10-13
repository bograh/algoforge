//! Simple exponential smoothing of a series.

/// Smooths `data` with factor `alpha`, returning one smoothed value per input.
///
/// Returns `None` if `data` is empty or `alpha` is not in `(0, 1]`.
pub fn exponential_smoothing(_data: &[f64], _alpha: f64) -> Option<Vec<f64>> {
    todo!()
}
