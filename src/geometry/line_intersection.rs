//! Intersection of two infinite lines, and of two closed segments.
//!
//! Each line is written as `p + t * r`. Setting the two parametric forms equal
//! gives a 2x2 linear system whose solution `t` locates the crossing point. The
//! determinant is the cross product of the two directions. A determinant that
//! is tiny relative to the direction lengths means the lines are parallel, so
//! the function returns `None` rather than a point far away.
//!
//! - Time: O(1)
//! - Space: O(1)

/// Relative tolerance for treating two directions as parallel.
const PARALLEL_EPS: f64 = 1e-12;
/// Tolerance on the segment parameters, so endpoints that touch still count.
const SEGMENT_EPS: f64 = 1e-12;

/// Returns the point where the infinite lines through `a1, a2` and `b1, b2` meet.
///
/// Returns `None` when the lines are parallel or coincident.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::line_intersection::line_intersection;
///
/// let (x, y) = line_intersection((0.0, 0.0), (2.0, 2.0), (0.0, 2.0), (2.0, 0.0)).unwrap();
/// assert!((x - 1.0).abs() < 1e-9);
/// assert!((y - 1.0).abs() < 1e-9);
/// ```
pub fn line_intersection(
    a1: (f64, f64),
    a2: (f64, f64),
    b1: (f64, f64),
    b2: (f64, f64),
) -> Option<(f64, f64)> {
    let (t, _) = parameters(a1, a2, b1, b2)?;
    Some((a1.0 + t * (a2.0 - a1.0), a1.1 + t * (a2.1 - a1.1)))
}

/// Returns the point where the two closed segments `a1..a2` and `b1..b2` cross.
///
/// Returns `None` when the segments do not touch or when they are parallel.
pub fn segment_intersection(
    a1: (f64, f64),
    a2: (f64, f64),
    b1: (f64, f64),
    b2: (f64, f64),
) -> Option<(f64, f64)> {
    let (t, u) = parameters(a1, a2, b1, b2)?;
    let within = |x: f64| (-SEGMENT_EPS..=1.0 + SEGMENT_EPS).contains(&x);
    if within(t) && within(u) {
        Some((a1.0 + t * (a2.0 - a1.0), a1.1 + t * (a2.1 - a1.1)))
    } else {
        None
    }
}

/// Solves `a1 + t * r == b1 + u * s` and returns `(t, u)`.
///
/// Parallelism is judged relative to the lengths of the two directions, so a
/// tiny but nonzero cross product from nearly parallel input is rejected.
fn parameters(
    a1: (f64, f64),
    a2: (f64, f64),
    b1: (f64, f64),
    b2: (f64, f64),
) -> Option<(f64, f64)> {
    let r = (a2.0 - a1.0, a2.1 - a1.1);
    let s = (b2.0 - b1.0, b2.1 - b1.1);
    let denom = cross(r, s);
    let scale = r.0.hypot(r.1) * s.0.hypot(s.1);
    if denom.abs() <= PARALLEL_EPS * scale {
        return None;
    }
    let qp = (b1.0 - a1.0, b1.1 - a1.1);
    Some((cross(qp, s) / denom, cross(qp, r) / denom))
}

fn cross(u: (f64, f64), v: (f64, f64)) -> f64 {
    u.0 * v.1 - u.1 * v.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_point(p: (f64, f64), x: f64, y: f64) {
        assert!((p.0 - x).abs() < 1e-9, "x: {} != {x}", p.0);
        assert!((p.1 - y).abs() < 1e-9, "y: {} != {y}", p.1);
    }

    #[test]
    fn diagonals_cross_at_center() {
        let p = line_intersection((0.0, 0.0), (2.0, 2.0), (0.0, 2.0), (2.0, 0.0))
            .expect("crossing lines");
        assert_point(p, 1.0, 1.0);
    }

    #[test]
    fn perpendicular_lines_meet_at_axis_point() {
        let p = line_intersection((0.0, 3.0), (5.0, 3.0), (2.0, 0.0), (2.0, 9.0))
            .expect("perpendicular lines");
        assert_point(p, 2.0, 3.0);
    }

    #[test]
    fn intersection_outside_segments_is_still_returned() {
        let p = line_intersection((0.0, 0.0), (1.0, 1.0), (3.0, 0.0), (3.0, 3.0))
            .expect("lines are not parallel");
        assert_point(p, 3.0, 3.0);
    }

    #[test]
    fn parallel_lines_give_none() {
        assert!(line_intersection((0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)).is_none());
    }

    #[test]
    fn coincident_lines_give_none() {
        assert!(line_intersection((0.0, 0.0), (1.0, 1.0), (2.0, 2.0), (5.0, 5.0)).is_none());
    }

    #[test]
    fn nearly_parallel_lines_are_rejected() {
        let p = line_intersection((0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0 + 1e-15));
        assert!(p.is_none());
    }

    #[test]
    fn segment_crossing_inside_both() {
        let p = segment_intersection((0.0, 0.0), (2.0, 2.0), (0.0, 2.0), (2.0, 0.0))
            .expect("segments cross");
        assert_point(p, 1.0, 1.0);
    }

    #[test]
    fn segment_crossing_beyond_one_segment_is_none() {
        let p = segment_intersection((0.0, 0.0), (1.0, 1.0), (3.0, 0.0), (3.0, 3.0));
        assert!(p.is_none());
    }

    #[test]
    fn segments_touching_at_endpoint_count() {
        let p = segment_intersection((0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (1.0, 1.0))
            .expect("shared endpoint");
        assert_point(p, 1.0, 0.0);
    }
}
