//! Triangle area from side lengths using Heron's formula.

/// Returns the area of the triangle with side lengths `a`, `b` and `c`.
///
/// Returns `None` if a side is not a positive finite number or if the sides
/// violate the triangle inequality.
pub fn heron_area(a: f64, b: f64, c: f64) -> Option<f64> {
    if [a, b, c].iter().any(|&s| !s.is_finite() || s <= 0.0) {
        return None;
    }
    let s = (a + b + c) / 2.0;
    let product = s * (s - a) * (s - b) * (s - c);
    if product < 0.0 {
        return None;
    }
    Some(product.sqrt())
}
