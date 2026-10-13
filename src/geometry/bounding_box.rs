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
    pub fn contains(&self, point: (f64, f64)) -> bool {
        (self.min_x..=self.max_x).contains(&point.0) && (self.min_y..=self.max_y).contains(&point.1)
    }
}

/// Returns the smallest box containing every point, or `None` if `points` is empty.
pub fn bounding_box(points: &[(f64, f64)]) -> Option<BoundingBox> {
    let (&(x0, y0), rest) = points.split_first()?;
    let mut bb = BoundingBox {
        min_x: x0,
        min_y: y0,
        max_x: x0,
        max_y: y0,
    };
    for &(x, y) in rest {
        bb.min_x = bb.min_x.min(x);
        bb.min_y = bb.min_y.min(y);
        bb.max_x = bb.max_x.max(x);
        bb.max_y = bb.max_y.max(y);
    }
    Some(bb)
}
