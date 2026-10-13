//! Circumcircle of a triangle.

/// A circle described by its center and radius.
#[derive(Debug, Clone, Copy)]
pub struct Circle {
    /// Center of the circle.
    pub center: (f64, f64),
    /// Radius of the circle.
    pub radius: f64,
}

/// Returns the circle through the three points of a triangle.
///
/// Returns `None` when the points are collinear or degenerate.
pub fn circumcircle(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> Option<Circle> {
    // Translate so that `c` is the origin, which keeps the formula well conditioned.
    let (ax, ay) = (a.0 - c.0, a.1 - c.1);
    let (bx, by) = (b.0 - c.0, b.1 - c.1);
    let d = 2.0 * (ax * by - ay * bx);
    if d == 0.0 {
        return None;
    }
    let a2 = ax * ax + ay * ay;
    let b2 = bx * bx + by * by;
    let ux = (by * a2 - ay * b2) / d;
    let uy = (ax * b2 - bx * a2) / d;
    Some(Circle {
        center: (c.0 + ux, c.1 + uy),
        radius: ux.hypot(uy),
    })
}
