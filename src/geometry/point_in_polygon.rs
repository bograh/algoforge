//! Point-in-polygon test with ray casting.

/// Returns `true` if `point` lies inside the polygon given by its vertices.
///
/// Casts a horizontal ray to the right of `point` and counts how many polygon
/// edges it crosses. An odd count means the point is inside. The polygon is
/// closed implicitly from the last vertex back to the first.
pub fn point_in_polygon(point: (f64, f64), polygon: &[(f64, f64)]) -> bool {
    let (x, y) = point;
    let n = polygon.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    for (&(xi, yi), &(xj, yj)) in polygon.iter().zip(polygon.iter().cycle().skip(n - 1)) {
        // The edge straddles the ray's height, so the crossing x is well defined.
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];

    #[test]
    fn interior_point_is_inside() {
        assert!(point_in_polygon((2.0, 2.0), &SQUARE));
    }

    #[test]
    fn exterior_points_are_outside() {
        assert!(!point_in_polygon((5.0, 2.0), &SQUARE));
        assert!(!point_in_polygon((-1.0, -1.0), &SQUARE));
    }

    #[test]
    fn concave_polygon_notch_is_outside() {
        // An arrowhead-like notch cut into the top edge.
        let notched = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (2.0, 1.0), (0.0, 4.0)];
        assert!(point_in_polygon((1.0, 1.0), &notched));
        assert!(!point_in_polygon((2.0, 3.0), &notched));
    }

    #[test]
    fn ray_through_vertex_is_handled() {
        // The horizontal ray through (0, 2) passes exactly through a vertex.
        let diamond = [(2.0, 0.0), (4.0, 2.0), (2.0, 4.0), (0.0, 2.0)];
        assert!(point_in_polygon((1.0, 2.0), &diamond));
        assert!(!point_in_polygon((-1.0, 2.0), &diamond));
    }

    #[test]
    fn degenerate_polygon_contains_nothing() {
        assert!(!point_in_polygon((0.0, 0.0), &[]));
        assert!(!point_in_polygon((0.0, 0.0), &[(0.0, 0.0), (1.0, 1.0)]));
    }
}
