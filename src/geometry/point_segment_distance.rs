//! Distance from a point to a line segment.

/// Returns the shortest distance from `point` to the segment `start..end`.
///
/// A zero-length segment is treated as a single point.
pub fn point_segment_distance(point: (f64, f64), start: (f64, f64), end: (f64, f64)) -> f64 {
    let dx = end.0 - start.0;
    let dy = end.1 - start.1;
    let len_sq = dx * dx + dy * dy;
    // Project the point onto the segment's line, then clamp to the segment.
    let t = if len_sq == 0.0 {
        0.0
    } else {
        let along = (point.0 - start.0) * dx + (point.1 - start.1) * dy;
        (along / len_sq).clamp(0.0, 1.0)
    };
    let px = start.0 + t * dx;
    let py = start.1 + t * dy;
    ((point.0 - px).powi(2) + (point.1 - py).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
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
}
