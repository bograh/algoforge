//! Polygon area with the shoelace formula.
//!
//! The shoelace (or surveyor's) formula sums the cross products of consecutive
//! vertices. Each term `x_i * y_{i+1} - x_{i+1} * y_i` is twice the signed area
//! of the triangle formed with the origin, and the terms add up to twice the
//! polygon's signed area. The sign is positive for counter-clockwise order.
//!
//! - Time: O(n) for n vertices, a single pass with no allocation
//! - Space: O(1)

/// Signed area of the polygon whose vertices are given in order.
///
/// Positive for counter-clockwise vertex order, negative for clockwise.
/// Polygons with fewer than three vertices have zero area.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::shoelace_area::signed_area;
///
/// let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
/// assert!((signed_area(&square) - 4.0).abs() < 1e-9);
/// ```
pub fn signed_area(polygon: &[(f64, f64)]) -> f64 {
    if polygon.len() < 3 {
        return 0.0;
    }
    let sum: f64 = polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
        .sum();
    sum / 2.0
}

/// Unsigned area of the polygon, independent of vertex order.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::shoelace_area::area;
///
/// let clockwise = [(0.0, 0.0), (0.0, 3.0), (4.0, 0.0)];
/// assert!((area(&clockwise) - 6.0).abs() < 1e-9);
/// ```
pub fn area(polygon: &[(f64, f64)]) -> f64 {
    signed_area(polygon).abs()
}

/// Returns `true` if the vertices wind counter-clockwise.
///
/// Degenerate polygons with zero signed area return `false`.
pub fn is_counter_clockwise(polygon: &[(f64, f64)]) -> bool {
    signed_area(polygon) > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_square_area() {
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        assert!((signed_area(&square) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn clockwise_order_is_negative() {
        let square = [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)];
        assert!((signed_area(&square) + 1.0).abs() < 1e-9);
    }

    #[test]
    fn triangle_area() {
        let triangle = [(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)];
        assert!((signed_area(&triangle) - 6.0).abs() < 1e-9);
    }

    #[test]
    fn fewer_than_three_vertices_is_zero() {
        assert!(signed_area(&[]).abs() < 1e-9);
        assert!(signed_area(&[(1.0, 1.0)]).abs() < 1e-9);
        assert!(signed_area(&[(0.0, 0.0), (5.0, 5.0)]).abs() < 1e-9);
    }

    #[test]
    fn translation_does_not_change_area() {
        let shape = [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (0.0, 2.0)];
        let moved = [
            (100.0, -50.0),
            (103.0, -50.0),
            (103.0, -48.0),
            (100.0, -48.0),
        ];
        assert!((signed_area(&shape) - signed_area(&moved)).abs() < 1e-6);
    }

    #[test]
    fn area_ignores_winding_direction() {
        let ccw = [(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)];
        let cw = [(0.0, 0.0), (0.0, 3.0), (4.0, 0.0)];
        assert!((area(&ccw) - 6.0).abs() < 1e-9);
        assert!((area(&cw) - 6.0).abs() < 1e-9);
    }

    #[test]
    fn winding_helper_detects_direction() {
        let ccw = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
        let cw = [(0.0, 0.0), (1.0, 1.0), (1.0, 0.0)];
        assert!(is_counter_clockwise(&ccw));
        assert!(!is_counter_clockwise(&cw));
        assert!(!is_counter_clockwise(&[(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)]));
    }
}
