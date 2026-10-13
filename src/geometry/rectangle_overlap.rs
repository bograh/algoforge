//! Axis-aligned rectangle intersection.
//!
//! Two axis-aligned rectangles overlap in a rectangle whose lower bounds are the
//! larger of the two lower bounds and whose upper bounds are the smaller of the
//! two upper bounds. The overlap is only kept when it has positive width and
//! height, so rectangles that merely touch along an edge or corner do not count
//! as overlapping.
//!
//! - Time: O(1)
//! - Space: O(1)

/// An axis-aligned rectangle with `min_*` no greater than `max_*`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl Rect {
    /// Creates a rectangle from two opposite corners, in any order.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::geometry::rectangle_overlap::Rect;
    ///
    /// let r = Rect::new(3.0, 3.0, 1.0, 1.0);
    /// assert_eq!((r.min_x, r.min_y, r.max_x, r.max_y), (1.0, 1.0, 3.0, 3.0));
    /// ```
    pub fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Self {
            min_x: x1.min(x2),
            min_y: y1.min(y2),
            max_x: x1.max(x2),
            max_y: y1.max(y2),
        }
    }
}

/// Returns the overlapping region of `a` and `b`, or `None` if they share no
/// interior. Rectangles that only touch along an edge or corner do not overlap.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::rectangle_overlap::{intersection, Rect};
///
/// let a = Rect::new(0.0, 0.0, 2.0, 2.0);
/// let b = Rect::new(1.0, 1.0, 3.0, 3.0);
/// assert_eq!(intersection(&a, &b), Some(Rect::new(1.0, 1.0, 2.0, 2.0)));
/// ```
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_overlap_gives_shared_region() {
        let a = Rect::new(0.0, 0.0, 2.0, 2.0);
        let b = Rect::new(1.0, 1.0, 3.0, 3.0);
        assert_eq!(intersection(&a, &b), Some(Rect::new(1.0, 1.0, 2.0, 2.0)));
    }

    #[test]
    fn contained_rectangle_is_the_intersection() {
        let outer = Rect::new(0.0, 0.0, 10.0, 10.0);
        let inner = Rect::new(2.0, 3.0, 4.0, 5.0);
        assert_eq!(intersection(&outer, &inner), Some(inner));
        assert_eq!(intersection(&inner, &outer), Some(inner));
    }

    #[test]
    fn touching_edges_do_not_overlap() {
        let a = Rect::new(0.0, 0.0, 1.0, 1.0);
        let right = Rect::new(1.0, 0.0, 2.0, 1.0);
        let corner = Rect::new(1.0, 1.0, 2.0, 2.0);
        assert!(!overlaps(&a, &right));
        assert!(!overlaps(&a, &corner));
        assert_eq!(intersection(&a, &right), None);
    }

    #[test]
    fn disjoint_rectangles_do_not_overlap() {
        let a = Rect::new(0.0, 0.0, 1.0, 1.0);
        let far = Rect::new(5.0, 5.0, 6.0, 6.0);
        assert!(!overlaps(&a, &far));
    }

    #[test]
    fn overlap_is_symmetric() {
        let a = Rect::new(-1.0, -1.0, 0.5, 0.5);
        let b = Rect::new(0.0, 0.0, 2.0, 2.0);
        assert!(overlaps(&a, &b));
        assert!(overlaps(&b, &a));
        assert_eq!(intersection(&a, &b), intersection(&b, &a));
    }

    #[test]
    fn inverted_corners_are_normalised() {
        assert_eq!(Rect::new(3.0, 3.0, 1.0, 1.0), Rect::new(1.0, 1.0, 3.0, 3.0));
        let inverted = Rect::new(2.0, 2.0, 0.0, 0.0);
        let b = Rect::new(1.0, 1.0, 3.0, 3.0);
        assert_eq!(
            intersection(&inverted, &b),
            Some(Rect::new(1.0, 1.0, 2.0, 2.0))
        );
    }
}
