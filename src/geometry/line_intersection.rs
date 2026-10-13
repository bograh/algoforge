//! Intersection of two infinite lines.

/// Returns the point where the infinite lines through `a1, a2` and `b1, b2` meet.
///
/// Returns `None` when the lines are parallel or coincident.
pub fn line_intersection(
    a1: (f64, f64),
    a2: (f64, f64),
    b1: (f64, f64),
    b2: (f64, f64),
) -> Option<(f64, f64)> {
    let r = (a2.0 - a1.0, a2.1 - a1.1);
    let s = (b2.0 - b1.0, b2.1 - b1.1);
    let denom = cross(r, s);
    if denom == 0.0 {
        return None;
    }
    let qp = (b1.0 - a1.0, b1.1 - a1.1);
    let t = cross(qp, s) / denom;
    Some((a1.0 + t * r.0, a1.1 + t * r.1))
}

fn cross(u: (f64, f64), v: (f64, f64)) -> f64 {
    u.0 * v.1 - u.1 * v.0
}
