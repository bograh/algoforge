//! Simple moving average of a series.

/// Returns the simple moving average of `data` over windows of length `window`.
///
/// The result has `data.len() - window + 1` values. Returns `None` if `window` is
/// zero or longer than `data`.
pub fn simple_moving_average(data: &[f64], window: usize) -> Option<Vec<f64>> {
    if window == 0 || window > data.len() {
        return None;
    }
    let w = window as f64;
    Some(
        data.windows(window)
            .map(|chunk| chunk.iter().sum::<f64>() / w)
            .collect(),
    )
}
