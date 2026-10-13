//! Axis-aligned bounding box of a point set.
//!
//! The box is found in one pass by tracking the running minimum and maximum of
//! each coordinate. Corners are inclusive, so a single point yields a zero-size
//! box. Inputs containing NaN or infinite coordinates are rejected because
//! `f64::min` and `f64::max` would otherwise silently ignore them.
//!
//! - Time: O(n)
//! - Space: O(1) beyond the input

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

/// Returns the smallest box containing every point, or `None` if `points` is
/// empty or contains a NaN or infinite coordinate.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::bounding_box::bounding_box;
///
/// let bb = bounding_box(&[(1.0, 5.0), (-2.0, 3.0), (4.0, -1.0)]).unwrap();
/// assert_eq!((bb.min_x, bb.min_y, bb.max_x, bb.max_y), (-2.0, -1.0, 4.0, 5.0));
/// assert!(bb.contains((0.0, 0.0)));
/// assert!(!bb.contains((5.0, 0.0)));
/// ```
pub fn bounding_box(points: &[(f64, f64)]) -> Option<BoundingBox> {
    if points
        .iter()
        .any(|&(x, y)| !x.is_finite() || !y.is_finite())
    {
        return None;
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_spans_all_points() {
        let points = [(1.0, 5.0), (-2.0, 3.0), (4.0, -1.0), (0.5, 0.5)];
        let bb = bounding_box(&points).unwrap();
        assert_eq!(
            bb,
            BoundingBox {
                min_x: -2.0,
                min_y: -1.0,
                max_x: 4.0,
                max_y: 5.0,
            }
        );
    }

    #[test]
    fn single_point_gives_degenerate_box() {
        let bb = bounding_box(&[(3.0, 7.0)]).unwrap();
        assert_eq!((bb.min_x, bb.max_x), (3.0, 3.0));
        assert_eq!((bb.min_y, bb.max_y), (7.0, 7.0));
    }

    #[test]
    fn empty_input_has_no_box() {
        assert_eq!(bounding_box(&[]), None);
    }

    #[test]
    fn contains_includes_border() {
        let bb = bounding_box(&[(0.0, 0.0), (2.0, 2.0)]).unwrap();
        assert!(bb.contains((0.0, 0.0)));
        assert!(bb.contains((2.0, 1.0)));
        assert!(bb.contains((1.0, 1.0)));
        assert!(!bb.contains((2.5, 1.0)));
        assert!(!bb.contains((1.0, -0.1)));
    }

    #[test]
    fn nan_or_infinite_coordinates_are_rejected() {
        assert_eq!(bounding_box(&[(0.0, 0.0), (f64::NAN, 1.0)]), None);
        assert_eq!(bounding_box(&[(0.0, f64::INFINITY)]), None);
    }
}
