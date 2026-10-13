//! Horner's rule for polynomial evaluation.

/// Evaluates the polynomial `c0 + c1 x + c2 x^2 + ...` at `x`, where
/// `coefficients` lists `c0, c1, ...` from the constant term upward.
///
/// Returns `None` if `coefficients` is empty.
pub fn horner(coefficients: &[f64], x: f64) -> Option<f64> {
    if coefficients.is_empty() {
        return None;
    }
    Some(coefficients.iter().rev().fold(0.0, |acc, &c| acc * x + c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_polynomial_gives_none() {
        assert_eq!(horner(&[], 2.0), None);
    }

    #[test]
    fn constant_polynomial_ignores_x() {
        assert_eq!(horner(&[7.0], 123.0), Some(7.0));
    }

    #[test]
    fn evaluates_quadratic() {
        // 1 + 2x + 3x^2 at x = 2 is 1 + 4 + 12 = 17.
        assert_eq!(horner(&[1.0, 2.0, 3.0], 2.0), Some(17.0));
    }

    #[test]
    fn evaluates_at_zero_to_constant_term() {
        assert_eq!(horner(&[5.0, -3.0, 9.0], 0.0), Some(5.0));
    }

    #[test]
    fn matches_naive_power_sum() {
        let coeffs = [2.0, -1.0, 0.5, 4.0, -0.25];
        let x = 1.5_f64;
        let naive: f64 = coeffs
            .iter()
            .enumerate()
            .map(|(k, &c)| c * x.powi(k as i32))
            .sum();
        assert!((horner(&coeffs, x).unwrap() - naive).abs() < 1e-12);
    }

    #[test]
    fn handles_negative_inputs() {
        // x^3 - x at x = -2 is -8 + 2 = -6.
        assert_eq!(horner(&[0.0, -1.0, 0.0, 1.0], -2.0), Some(-6.0));
    }
}
