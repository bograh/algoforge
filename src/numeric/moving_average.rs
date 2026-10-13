//! Simple moving average of a series.

/// Returns the simple moving average of `data` over windows of length `window`.
///
/// The result has `data.len() - window + 1` values. Returns `None` if `window` is
/// zero or longer than `data`.
pub fn simple_moving_average(_data: &[f64], _window: usize) -> Option<Vec<f64>> {
    todo!()
}
