//! Horner's rule for polynomial evaluation.
//!
//! A polynomial of degree `n` written in power form needs `n` powers of `x`, and
//! evaluating each term separately costs about `2n` multiplications. Horner's rule
//! nests the expression instead: `c0 + x (c1 + x (c2 + ...))`. That takes exactly
//! `n` multiplications and `n` additions, and it stays stable because it never
//! forms large powers of `x` on their own.
//!
//! Coefficients are given from the constant term upward. The loop walks them from
//! the top, so each step folds the next coefficient into the running value.
//! [`horner_with_derivative`] runs a second accumulator alongside, giving the
//! derivative for free, which is useful in Newton-type root finders.
//!
//! - Time: O(n) for `n` coefficients
//! - Space: O(1)

/// Evaluates the polynomial `c0 + c1 x + c2 x^2 + ...` at `x`, where
/// `coefficients` lists `c0, c1, ...` from the constant term upward.
///
/// Returns `None` if `coefficients` is empty.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::horner::horner;
///
/// // 1 + 2x + 3x^2 at x = 2.
/// assert_eq!(horner(&[1.0, 2.0, 3.0], 2.0), Some(17.0));
/// assert_eq!(horner(&[], 2.0), None);
/// ```
pub fn horner(coefficients: &[f64], x: f64) -> Option<f64> {
    if coefficients.is_empty() {
        return None;
    }
    Some(coefficients.iter().rev().fold(0.0, |acc, &c| acc * x + c))
}

/// Evaluates the polynomial and its derivative at `x` in one pass.
///
/// Returns `(p(x), p'(x))`, or `None` if `coefficients` is empty. The derivative
/// comes from a second Horner accumulator, so it costs one extra multiply-add per
/// coefficient, and it is what Newton's method needs.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::horner::horner_with_derivative;
///
/// // p(x) = x^3 - x, so p(-2) = -6 and p'(-2) = 11.
/// let (value, slope) = horner_with_derivative(&[0.0, -1.0, 0.0, 1.0], -2.0).unwrap();
/// assert_eq!((value, slope), (-6.0, 11.0));
/// ```
pub fn horner_with_derivative(coefficients: &[f64], x: f64) -> Option<(f64, f64)> {
    if coefficients.is_empty() {
        return None;
    }
    let (value, derivative) = coefficients
        .iter()
        .rev()
        .fold((0.0, 0.0), |(p, dp), &c| (p * x + c, dp * x + p));
    Some((value, derivative))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_polynomial_gives_none() {
        assert_eq!(horner(&[], 2.0), None);
        assert_eq!(horner_with_derivative(&[], 2.0), None);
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

    #[test]
    fn derivative_of_cubic() {
        // p(x) = x^3 - x, so p'(x) = 3x^2 - 1; at x = -2 that is 11.
        let (value, slope) = horner_with_derivative(&[0.0, -1.0, 0.0, 1.0], -2.0).unwrap();
        assert_eq!(value, -6.0);
        assert_eq!(slope, 11.0);
    }

    #[test]
    fn derivative_of_constant_is_zero() {
        assert_eq!(horner_with_derivative(&[4.0], 9.0), Some((4.0, 0.0)));
    }
}
