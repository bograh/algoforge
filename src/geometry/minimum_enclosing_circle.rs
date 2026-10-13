//! Minimum enclosing circle (Welzl's algorithm).

/// A circle described by its center and radius.
#[derive(Debug, Clone, Copy)]
pub struct Circle {
    /// Center of the circle.
    pub center: (f64, f64),
    /// Radius of the circle.
    pub radius: f64,
}

/// Returns the smallest circle that contains every point.
///
/// Returns `None` for an empty input.
pub fn minimum_enclosing_circle(_points: &[(f64, f64)]) -> Option<Circle> {
    todo!()
}
