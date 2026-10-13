//! Min-max normalisation.

/// Spans narrower than this are treated as constant data.
const EPSILON: f64 = 1e-12;

/// Returns the smallest and largest value, or `None` for an empty slice.
pub fn min_max(values: &[f64]) -> Option<(f64, f64)> {
    let mut lo = *values.first()?;
    let mut hi = lo;
    for &x in values {
        lo = lo.min(x);
        hi = hi.max(x);
    }
    Some((lo, hi))
}

/// Scales `values` linearly into the range `[0, 1]`.
///
/// Returns `None` for an empty slice. A constant slice maps to all zeros.
pub fn normalize(values: &[f64]) -> Option<Vec<f64>> {
    let (lo, hi) = min_max(values)?;
    let span = hi - lo;
    if span < EPSILON {
        return Some(vec![0.0; values.len()]);
    }
    Some(values.iter().map(|&x| (x - lo) / span).collect())
}
