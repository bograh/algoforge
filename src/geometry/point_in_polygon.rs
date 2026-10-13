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
