//! Distance from a point to a line segment.
//!
//! The segment is parametrised as `start + t * (end - start)`. The point is
//! projected onto that line to get `t = (p - start) . dir / |dir|^2`, then `t`
//! is clamped to `[0, 1]` so the nearest location stays on the segment. A
//! zero-length segment would divide by zero, so it is handled as the single
//! point `start`.
//!
//! - Time: O(1)
//! - Space: O(1)

/// Returns the point on the segment `start..end` that is closest to `point`.
///
/// The projection parameter is clamped to `[0, 1]`, so the result is always an
/// endpoint or a point between them. A zero-length segment returns `start`.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::point_segment_distance::closest_point_on_segment;
///
/// let (x, y) = closest_point_on_segment((3.0, 1.0), (0.0, 0.0), (2.0, 0.0));
/// assert!((x - 2.0).abs() < 1e-9);
/// assert!(y.abs() < 1e-9);
/// ```
pub fn closest_point_on_segment(
    point: (f64, f64),
    start: (f64, f64),
    end: (f64, f64),
) -> (f64, f64) {
    let dx = end.0 - start.0;
    let dy = end.1 - start.1;
    let len_sq = dx * dx + dy * dy;
    let t = if len_sq == 0.0 {
        0.0
    } else {
        let along = (point.0 - start.0) * dx + (point.1 - start.1) * dy;
        (along / len_sq).clamp(0.0, 1.0)
    };
    (start.0 + t * dx, start.1 + t * dy)
}

/// Returns the shortest distance from `point` to the segment `start..end`.
///
/// A zero-length segment is treated as a single point.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::point_segment_distance::point_segment_distance;
///
/// let d = point_segment_distance((0.0, 1.0), (-1.0, 0.0), (1.0, 0.0));
/// assert!((d - 1.0).abs() < 1e-9);
/// ```
pub fn point_segment_distance(point: (f64, f64), start: (f64, f64), end: (f64, f64)) -> f64 {
    let (cx, cy) = closest_point_on_segment(point, start, end);
    // `hypot` avoids overflow when the coordinates are very large.
    (point.0 - cx).hypot(point.1 - cy)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    fn assert_point(p: (f64, f64), x: f64, y: f64) {
        assert_close(p.0, x);
        assert_close(p.1, y);
    }

    #[test]
    fn perpendicular_foot_inside_segment() {
        let d = point_segment_distance((4.0, 3.0), (0.0, 0.0), (10.0, 0.0));
        assert_close(d, 3.0);
    }

    #[test]
    fn projection_clamps_to_endpoints() {
        assert_close(
            point_segment_distance((-3.0, 4.0), (0.0, 0.0), (10.0, 0.0)),
            5.0,
        );
        assert_close(
            point_segment_distance((13.0, 4.0), (0.0, 0.0), (10.0, 0.0)),
            5.0,
        );
    }

    #[test]
    fn point_on_segment_has_zero_distance() {
        assert_close(
            point_segment_distance((2.5, 0.0), (0.0, 0.0), (10.0, 0.0)),
            0.0,
        );
    }

    #[test]
    fn zero_length_segment_is_a_point() {
        assert_close(
            point_segment_distance((4.0, 5.0), (1.0, 1.0), (1.0, 1.0)),
            5.0,
        );
    }

    #[test]
    fn diagonal_segment() {
        let d = point_segment_distance((2.0, 0.0), (0.0, 0.0), (2.0, 2.0));
        assert_close(d, 2.0_f64.sqrt());
    }

    #[test]
    fn closest_point_inside_segment() {
        let p = closest_point_on_segment((4.0, 3.0), (0.0, 0.0), (10.0, 0.0));
        assert_point(p, 4.0, 0.0);
    }

    #[test]
    fn closest_point_is_clamped() {
        let before = closest_point_on_segment((-3.0, 4.0), (0.0, 0.0), (10.0, 0.0));
        assert_point(before, 0.0, 0.0);
        let after = closest_point_on_segment((13.0, 4.0), (0.0, 0.0), (10.0, 0.0));
        assert_point(after, 10.0, 0.0);
    }

    #[test]
    fn zero_length_closest_point_is_start() {
        let p = closest_point_on_segment((4.0, 5.0), (1.0, 1.0), (1.0, 1.0));
        assert_point(p, 1.0, 1.0);
    }

    #[test]
    fn huge_coordinates_do_not_overflow() {
        let d = point_segment_distance((1e200, 0.0), (0.0, 0.0), (0.0, 0.0));
        assert!(d.is_finite());
        assert!((d - 1e200).abs() / 1e200 < 1e-9);
    }
}
