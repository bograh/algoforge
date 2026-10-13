//! Pearson correlation coefficient.

/// Below this sum of squared deviations a series is treated as constant.
const EPSILON: f64 = 1e-12;

/// Returns the Pearson correlation of `x` and `y`, in the range -1 to 1.
///
/// Returns `None` if the lengths differ, there are fewer than two pairs, or either series
/// has (near-)zero variance.
pub fn correlation(x: &[f64], y: &[f64]) -> Option<f64> {
    if x.len() != y.len() || x.len() < 2 {
        return None;
    }
    let n = x.len() as f64;
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    let mut syy = 0.0;
    for (&a, &b) in x.iter().zip(y) {
        let dx = a - mean_x;
        let dy = b - mean_y;
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    if sxx < EPSILON || syy < EPSILON {
        return None;
    }
    Some((sxy / (sxx.sqrt() * syy.sqrt())).clamp(-1.0, 1.0))
}
