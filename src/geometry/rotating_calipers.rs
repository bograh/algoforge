//! Rotating calipers for convex polygon diameter.

/// Finds the farthest pair of vertices of a convex polygon.
///
/// The polygon must be given in counter-clockwise order. Returns `None` when
/// fewer than two vertices are given.
pub fn convex_diameter(polygon: &[(f64, f64)]) -> Option<((f64, f64), (f64, f64))> {
    let n = polygon.len();
    if n < 2 {
        return None;
    }
    if n == 2 {
        return Some((polygon[0], polygon[1]));
    }
    let mut best = (polygon[0], polygon[1]);
    let mut best_sq = squared_distance(polygon[0], polygon[1]);
    let mut j = 1;
    for (i, &a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % n];
        // Advance the opposite vertex while it lies farther from edge a -> b.
        while cross(a, b, polygon[(j + 1) % n]) > cross(a, b, polygon[j]) {
            j = (j + 1) % n;
        }
        let far = polygon[j];
        for (p, q) in [(a, far), (b, far)] {
            let d = squared_distance(p, q);
            if d > best_sq {
                best_sq = d;
                best = (p, q);
            }
        }
    }
    Some(best)
}

/// Twice the signed area of triangle `a, b, p`. Positive when `p` lies left of `a -> b`.
fn cross(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

fn squared_distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    dx * dx + dy * dy
}
