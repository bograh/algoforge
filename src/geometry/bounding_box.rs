//! Axis-aligned bounding box of a point set.

/// An axis-aligned box with inclusive corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl BoundingBox {
    /// Returns `true` if `point` lies inside or on the border of the box.
    pub fn contains(&self, _point: (f64, f64)) -> bool {
        todo!()
    }
}

/// Returns the smallest box containing every point, or `None` if `points` is empty.
pub fn bounding_box(_points: &[(f64, f64)]) -> Option<BoundingBox> {
    todo!()
}
