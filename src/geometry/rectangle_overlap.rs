//! Axis-aligned rectangle intersection.

/// An axis-aligned rectangle with `min_*` no greater than `max_*`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl Rect {
    /// Creates a rectangle from two opposite corners.
    pub fn new(_x1: f64, _y1: f64, _x2: f64, _y2: f64) -> Self {
        todo!()
    }
}

/// Returns the overlapping region of `a` and `b`, or `None` if they share no
/// interior. Rectangles that only touch along an edge or corner do not overlap.
pub fn intersection(_a: &Rect, _b: &Rect) -> Option<Rect> {
    todo!()
}

/// Returns `true` if `a` and `b` share a region of positive area.
pub fn overlaps(_a: &Rect, _b: &Rect) -> bool {
    todo!()
}
