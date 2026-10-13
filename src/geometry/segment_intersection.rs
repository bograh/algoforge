//! Intersection test for two line segments.

/// Cross product of `q - p` and `r - p`. Its sign gives the side of `r`
/// relative to the directed line `p -> q`.
fn cross(p: (f64, f64), q: (f64, f64), r: (f64, f64)) -> f64 {
    (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
}

/// Returns `true` if segment `p1 -> p2` and segment `q1 -> q2` intersect.
///
/// Only proper crossings are detected: each segment's endpoints must lie
/// strictly on opposite sides of the other segment's line.
pub fn segments_intersect(p1: (f64, f64), p2: (f64, f64), q1: (f64, f64), q2: (f64, f64)) -> bool {
    let d1 = cross(q1, q2, p1);
    let d2 = cross(q1, q2, p2);
    let d3 = cross(p1, p2, q1);
    let d4 = cross(p1, p2, q2);
    d1 * d2 < 0.0 && d3 * d4 < 0.0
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
}
