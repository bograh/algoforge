//! Point-in-polygon test with ray casting.
//!
//! A horizontal ray is cast from the query point to the right. Each polygon
//! edge that the ray crosses flips the inside/outside state, so an odd number
//! of crossings means the point is inside. Edges are treated half-open (the
//! edge counts only when exactly one of its endpoints lies above the ray), so
//! a ray passing through a vertex is counted once, not twice. Points on the
//! boundary are detected up front and reported as inside.
//!
//! - Time: O(n) for a polygon with n vertices, one pass over the edges
//! - Space: O(1)

/// Returns `true` if `point` lies on the segment from `a` to `b`, endpoints
/// included.
fn on_edge(point: (f64, f64), a: (f64, f64), b: (f64, f64)) -> bool {
    let cross = (b.0 - a.0) * (point.1 - a.1) - (b.1 - a.1) * (point.0 - a.0);
    cross == 0.0
        && (a.0.min(b.0)..=a.0.max(b.0)).contains(&point.0)
        && (a.1.min(b.1)..=a.1.max(b.1)).contains(&point.1)
}

/// Returns `true` if `point` lies inside the polygon or on its boundary.
///
/// Casts a horizontal ray to the right of `point` and counts how many polygon
/// edges it crosses. An odd count means the point is inside. Points on the
/// boundary are checked first and count as inside. The polygon is closed
/// implicitly from the last vertex back to the first.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::point_in_polygon::point_in_polygon;
///
/// let l_shape = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 2.0), (2.0, 4.0), (0.0, 4.0)];
/// assert!(point_in_polygon((1.0, 3.0), &l_shape));
/// assert!(!point_in_polygon((3.0, 3.0), &l_shape));
/// // A point on the boundary counts as inside.
/// assert!(point_in_polygon((4.0, 1.0), &l_shape));
/// ```
pub fn point_in_polygon(point: (f64, f64), polygon: &[(f64, f64)]) -> bool {
    let (x, y) = point;
    let n = polygon.len();
    if n < 3 {
        return false;
    }
    let edges = || polygon.iter().zip(polygon.iter().cycle().skip(n - 1));
    if edges().any(|(&a, &b)| on_edge(point, b, a)) {
        return true;
    }
    let mut inside = false;
    for (&(xi, yi), &(xj, yj)) in edges() {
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

    #[test]
    fn edge_points_count_as_inside() {
        assert!(point_in_polygon((2.0, 0.0), &SQUARE));
        assert!(point_in_polygon((4.0, 3.0), &SQUARE));
    }

    #[test]
    fn vertices_count_as_inside() {
        assert!(point_in_polygon((0.0, 0.0), &SQUARE));
        assert!(point_in_polygon((4.0, 4.0), &SQUARE));
    }

    #[test]
    fn boundary_of_concave_notch_is_inside() {
        let notched = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (2.0, 1.0), (0.0, 4.0)];
        // Lies on the notch edge from (4, 4) to (2, 1).
        assert!(point_in_polygon((3.0, 2.5), &notched));
    }
}
