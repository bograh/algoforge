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
    }
}
