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
