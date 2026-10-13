//! Centroid of a simple polygon.

/// Returns the centroid of the area enclosed by a simple polygon.
///
/// Vertices may be listed clockwise or counter-clockwise. Returns `None` for an
/// empty input or a polygon with zero area.
pub fn polygon_centroid(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    let n = points.len();
    if n == 0 {
        return None;
    }
    let mut area2 = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    for (i, &(x0, y0)) in points.iter().enumerate() {
        let (x1, y1) = points[(i + 1) % n];
        let cross = x0 * y1 - x1 * y0;
        area2 += cross;
        cx += (x0 + x1) * cross;
        cy += (y0 + y1) * cross;
    }
    if area2 == 0.0 {
        return None;
    }
    let k = 3.0 * area2;
    Some((cx / k, cy / k))
}
