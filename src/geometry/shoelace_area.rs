//! Polygon area with the shoelace formula.

/// Signed area of the polygon whose vertices are given in order.
///
/// Positive for counter-clockwise vertex order, negative for clockwise.
/// Polygons with fewer than three vertices have zero area.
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
