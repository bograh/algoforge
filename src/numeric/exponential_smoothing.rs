//! Simple exponential smoothing of a series.

/// Smooths `data` with factor `alpha`, returning one smoothed value per input.
///
/// Returns `None` if `data` is empty or `alpha` is not in `(0, 1]`.
pub fn exponential_smoothing(data: &[f64], alpha: f64) -> Option<Vec<f64>> {
    let (&first, rest) = data.split_first()?;
    if !(alpha > 0.0 && alpha <= 1.0) {
        return None;
    }
    let mut out = Vec::with_capacity(data.len());
    let mut smoothed = first;
    out.push(smoothed);
    for &x in rest {
        smoothed = alpha * x + (1.0 - alpha) * smoothed;
        out.push(smoothed);
    }
    Some(out)
}
