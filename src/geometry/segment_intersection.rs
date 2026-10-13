//! Intersection test for two line segments.
//!
//! Two segments intersect when they cross properly, or when an endpoint of one
//! lies on the other (including collinear overlaps). The test first checks for
//! a proper crossing with orientation signs: each segment's endpoints must lie
//! strictly on opposite sides of the other segment's line. Degenerate cases
//! happen when a cross product is zero, meaning an endpoint is collinear with
//! the other segment. Those are resolved by checking whether the endpoint falls
//! inside the other segment's bounding box.
//!
//! - Time: O(1), four cross products and at most four bounding-box checks
//! - Space: O(1)

/// Cross product of `q - p` and `r - p`. Its sign gives the side of `r`
/// relative to the directed line `p -> q`.
fn cross(p: (f64, f64), q: (f64, f64), r: (f64, f64)) -> f64 {
    (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
}

/// Returns `true` if `r` lies within the bounding box of `p` and `q`.
///
/// Only meaningful when `r` is already known to be collinear with `p -> q`.
fn on_segment(p: (f64, f64), q: (f64, f64), r: (f64, f64)) -> bool {
    (p.0.min(q.0)..=p.0.max(q.0)).contains(&r.0) && (p.1.min(q.1)..=p.1.max(q.1)).contains(&r.1)
}

/// Returns `true` if segment `p1 -> p2` and segment `q1 -> q2` intersect.
///
/// Proper crossings, shared endpoints, endpoints touching the other segment
/// and collinear overlaps all count as intersections.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::segment_intersection::segments_intersect;
///
/// // An X shape crosses at (1, 1).
/// assert!(segments_intersect((0.0, 0.0), (2.0, 2.0), (0.0, 2.0), (2.0, 0.0)));
/// // Parallel segments never meet.
/// assert!(!segments_intersect((0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)));
/// ```
pub fn segments_intersect(p1: (f64, f64), p2: (f64, f64), q1: (f64, f64), q2: (f64, f64)) -> bool {
    let d1 = cross(q1, q2, p1);
    let d2 = cross(q1, q2, p2);
    let d3 = cross(p1, p2, q1);
    let d4 = cross(p1, p2, q2);

    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        return true;
    }
    (d1 == 0.0 && on_segment(q1, q2, p1))
        || (d2 == 0.0 && on_segment(q1, q2, p2))
        || (d3 == 0.0 && on_segment(p1, p2, q1))
        || (d4 == 0.0 && on_segment(p1, p2, q2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_diagonals_intersect() {
        assert!(segments_intersect(
            (0.0, 0.0),
            (2.0, 2.0),
            (0.0, 2.0),
            (2.0, 0.0)
        ));
    }

    #[test]
    fn separated_segments_do_not_intersect() {
        assert!(!segments_intersect(
            (0.0, 0.0),
            (1.0, 0.0),
            (2.0, 1.0),
            (3.0, 1.0)
        ));
    }

    #[test]
    fn crossing_is_symmetric_in_segment_order() {
        let a = ((0.0, 0.0), (4.0, 1.0));
        let b = ((1.0, 3.0), (3.0, -2.0));
        assert!(segments_intersect(a.0, a.1, b.0, b.1));
        assert!(segments_intersect(b.0, b.1, a.0, a.1));
    }

    #[test]
    fn parallel_disjoint_segments_do_not_intersect() {
        assert!(!segments_intersect(
            (0.0, 0.0),
            (4.0, 0.0),
            (0.0, 1.0),
            (4.0, 1.0)
        ));
    }

    #[test]
    fn line_crossing_outside_segment_extent() {
        // The infinite lines cross at (5, 0), beyond the first segment.
        assert!(!segments_intersect(
            (0.0, 0.0),
            (2.0, 0.0),
            (5.0, -1.0),
            (5.0, 1.0)
        ));
    }

    #[test]
    fn shared_endpoint_counts_as_intersection() {
        assert!(segments_intersect(
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 0.0),
            (2.0, 3.0)
        ));
    }

    #[test]
    fn endpoint_touching_interior_counts() {
        // The end of the second segment lands on the middle of the first.
        assert!(segments_intersect(
            (0.0, 0.0),
            (4.0, 0.0),
            (2.0, 2.0),
            (2.0, 0.0)
        ));
    }

    #[test]
    fn collinear_overlap_intersects() {
        assert!(segments_intersect(
            (0.0, 0.0),
            (3.0, 0.0),
            (2.0, 0.0),
            (5.0, 0.0)
        ));
    }

    #[test]
    fn collinear_gap_does_not_intersect() {
        assert!(!segments_intersect(
            (0.0, 0.0),
            (1.0, 0.0),
            (2.0, 0.0),
            (3.0, 0.0)
        ));
    }
}
