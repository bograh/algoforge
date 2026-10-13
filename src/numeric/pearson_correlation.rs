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

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn perfect_positive_and_negative_lines() {
        let x = [1.0, 2.0, 3.0, 4.0];
        assert!(close(correlation(&x, &[2.0, 4.0, 6.0, 8.0]).unwrap(), 1.0));
        assert!(close(correlation(&x, &[8.0, 6.0, 4.0, 2.0]).unwrap(), -1.0));
    }

    #[test]
    fn known_partial_correlation() {
        // Means are 3 and 3, the sums of products are 8, and both sums of squares are 10.
        let r = correlation(&[1.0, 2.0, 3.0, 4.0, 5.0], &[2.0, 1.0, 4.0, 3.0, 5.0]);
        assert!(close(r.unwrap(), 0.8));
    }

    #[test]
    fn rejects_bad_shapes() {
        assert_eq!(correlation(&[1.0, 2.0], &[1.0]), None);
        assert_eq!(correlation(&[1.0], &[1.0]), None);
        assert_eq!(correlation(&[], &[]), None);
    }

    #[test]
    fn rejects_constant_series() {
        assert_eq!(correlation(&[3.0, 3.0, 3.0], &[1.0, 2.0, 3.0]), None);
    }
}
