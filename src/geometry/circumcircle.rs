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
pub fn circumcircle(_a: (f64, f64), _b: (f64, f64), _c: (f64, f64)) -> Option<Circle> {
    todo!()
}
