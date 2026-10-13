//! Convexity test for simple polygons.

/// A point as `(x, y)`.
type Point = (f64, f64);

/// Turns with a cross product smaller than this are treated as straight.
const EPS: f64 = 1e-12;

/// Returns `true` if the polygon given by `points` (in order) is convex.
///
/// Collinear vertices are allowed. Polygons with fewer than three points, or
/// whose vertices are all collinear, are not convex.
pub fn is_convex_polygon(points: &[Point]) -> bool {
    let n = points.len();
    if n < 3 {
        return false;
    }
    let mut positive_turn: Option<bool> = None;
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % n];
        let c = points[(i + 2) % n];
        let cross = turn(a, b, c);
        if cross.abs() <= EPS {
            continue;
        }
        let is_left = cross > 0.0;
        match positive_turn {
            None => positive_turn = Some(is_left),
            Some(seen) if seen != is_left => return false,
            Some(_) => {}
        }
    }
    positive_turn.is_some()
}

/// Cross product of the edges `a -> b` and `b -> c`. Its sign is the turn direction.
fn turn(a: Point, b: Point, c: Point) -> f64 {
    (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0)
}
