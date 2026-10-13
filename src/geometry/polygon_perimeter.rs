//! Perimeter of a closed polygon.

/// Returns the total length of the closed polygon through `points`.
///
/// The last vertex is joined back to the first. Fewer than two vertices give `0.0`.
pub fn polygon_perimeter(points: &[(f64, f64)]) -> f64 {
    let n = points.len();
    if n < 2 {
        return 0.0;
    }
    let mut total = 0.0;
    for (i, &p) in points.iter().enumerate() {
        let q = points[(i + 1) % n];
        total += (q.0 - p.0).hypot(q.1 - p.1);
    }
    total
}
