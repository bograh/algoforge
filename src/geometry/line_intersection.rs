//! Intersection of two infinite lines.

/// Returns the point where the infinite lines through `a1, a2` and `b1, b2` meet.
///
/// Returns `None` when the lines are parallel or coincident.
pub fn line_intersection(
    a1: (f64, f64),
    a2: (f64, f64),
    b1: (f64, f64),
    b2: (f64, f64),
) -> Option<(f64, f64)> {
    let r = (a2.0 - a1.0, a2.1 - a1.1);
    let s = (b2.0 - b1.0, b2.1 - b1.1);
    let denom = cross(r, s);
    if denom == 0.0 {
        return None;
    }
    let qp = (b1.0 - a1.0, b1.1 - a1.1);
    let t = cross(qp, s) / denom;
    Some((a1.0 + t * r.0, a1.1 + t * r.1))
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
}
