//! Triangle area from side lengths using Heron's formula.
//!
//! Heron's formula computes `sqrt(s (s - a)(s - b)(s - c))` with `s` the
//! semi-perimeter. The implementation sorts the sides and uses the algebraically
//! equivalent form `sqrt((a + (b + c)) (c - (a - b)) (c + (a - b)) (a + (b - c))) / 4`
//! with `a >= b >= c`, which avoids the cancellation of the textbook product for
//! long, thin triangles.
//!
//! - Time: O(1)
//! - Space: O(1)
//! - Invalid input (non-finite or non-positive sides, or a violated triangle
//!   inequality) returns `None`

/// Relative slack allowed on the triangle inequality for rounding error.
const TOLERANCE: f64 = 1e-12;

/// Returns the area of the triangle with side lengths `a`, `b` and `c`.
///
/// Returns `None` if a side is not a positive finite number or if the sides
/// violate the triangle inequality.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::heron_triangle_area::heron_area;
///
/// let area = heron_area(3.0, 4.0, 5.0).unwrap();
/// assert!((area - 6.0).abs() < 1e-12);
/// assert_eq!(heron_area(1.0, 1.0, 3.0), None);
/// ```
pub fn heron_area(a: f64, b: f64, c: f64) -> Option<f64> {
    if [a, b, c].iter().any(|&s| !s.is_finite() || s <= 0.0) {
        return None;
    }
    let mut sides = [a, b, c];
    sides.sort_by(|x, y| y.total_cmp(x));
    let [a, b, c] = sides;
    if a > b + c + TOLERANCE * a {
        return None;
    }
    let product = (a + (b + c)) * (c - (a - b)) * (c + (a - b)) * (a + (b - c));
    Some(product.max(0.0).sqrt() / 4.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-9;

    #[test]
    fn right_triangle() {
        let area = heron_area(3.0, 4.0, 5.0).unwrap();
        assert!((area - 6.0).abs() < EPS);
    }

    #[test]
    fn equilateral_triangle() {
        let area = heron_area(2.0, 2.0, 2.0).unwrap();
        assert!((area - 3.0_f64.sqrt()).abs() < EPS);
    }

    #[test]
    fn area_does_not_depend_on_side_order() {
        let forward = heron_area(3.0, 4.0, 5.0).unwrap();
        let shuffled = heron_area(5.0, 3.0, 4.0).unwrap();
        assert!((forward - shuffled).abs() < EPS);
    }

    #[test]
    fn degenerate_triangle_has_zero_area() {
        let area = heron_area(1.0, 2.0, 3.0).unwrap();
        assert!(area.abs() < EPS);
    }

    #[test]
    fn invalid_triangles_return_none() {
        assert_eq!(heron_area(1.0, 1.0, 3.0), None);
        assert_eq!(heron_area(0.0, 1.0, 1.0), None);
        assert_eq!(heron_area(-1.0, 2.0, 2.0), None);
        assert_eq!(heron_area(f64::NAN, 1.0, 1.0), None);
    }

    #[test]
    fn thin_triangle_keeps_relative_precision() {
        // Heron's naive product loses most digits here; the sorted form does not.
        let area = heron_area(1.0, 1.0, 1e-9).unwrap();
        assert!((area - 5e-10).abs() < 1e-20);
    }
}
