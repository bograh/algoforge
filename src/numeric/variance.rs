//! Variance of a sample of real numbers.

/// Returns the population variance of `data`, or `None` if `data` is empty.
pub fn variance(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        return None;
    }
    let n = data.len() as f64;
    let mean = data.iter().sum::<f64>() / n;
    let squared_deviations: f64 = data.iter().map(|x| (x - mean).powi(2)).sum();
    Some(squared_deviations / n)
}
