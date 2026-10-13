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

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-12, "{a} != {e}");
        }
    }

    #[test]
    fn empty_input_gives_none() {
        assert_eq!(exponential_smoothing(&[], 0.5), None);
    }

    #[test]
    fn alpha_out_of_range_gives_none() {
        assert_eq!(exponential_smoothing(&[1.0], 0.0), None);
        assert_eq!(exponential_smoothing(&[1.0], -0.1), None);
        assert_eq!(exponential_smoothing(&[1.0], 1.5), None);
        assert_eq!(exponential_smoothing(&[1.0], f64::NAN), None);
    }

    #[test]
    fn alpha_one_is_the_series_itself() {
        let data = [3.0, 7.0, -2.0];
        assert_close(&exponential_smoothing(&data, 1.0).unwrap(), &data);
    }

    #[test]
    fn first_value_is_passed_through() {
        let out = exponential_smoothing(&[5.0, 1.0, 1.0], 0.5).unwrap();
        assert_eq!(out[0], 5.0);
    }

    #[test]
    fn hand_computed_recurrence() {
        // s0 = 10; s1 = 0.5 * 20 + 0.5 * 10 = 15; s2 = 0.5 * 10 + 0.5 * 15 = 12.5.
        let out = exponential_smoothing(&[10.0, 20.0, 10.0], 0.5).unwrap();
        assert_close(&out, &[10.0, 15.0, 12.5]);
    }

    #[test]
    fn constant_series_stays_constant() {
        let out = exponential_smoothing(&[4.0; 6], 0.3).unwrap();
        assert_close(&out, &[4.0; 6]);
    }
}
