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
    /// Creates a rectangle from its lower-left and upper-right corners, which
    /// must already be ordered.
    pub fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Self {
            min_x: x1,
            min_y: y1,
            max_x: x2,
            max_y: y2,
        }
    }
}

/// Returns the overlapping region of `a` and `b`, or `None` if they share no
/// interior. Rectangles that only touch along an edge or corner do not overlap.
pub fn intersection(a: &Rect, b: &Rect) -> Option<Rect> {
    let min_x = a.min_x.max(b.min_x);
    let min_y = a.min_y.max(b.min_y);
    let max_x = a.max_x.min(b.max_x);
    let max_y = a.max_y.min(b.max_y);
    if min_x < max_x && min_y < max_y {
        Some(Rect {
            min_x,
            min_y,
            max_x,
            max_y,
        })
    } else {
        None
    }
}

/// Returns `true` if `a` and `b` share a region of positive area.
pub fn overlaps(a: &Rect, b: &Rect) -> bool {
    intersection(a, b).is_some()
}
