//! Circumcircle of a triangle.

/// A circle described by its center and radius.
#[derive(Debug, Clone, Copy)]
pub struct Circle {
    /// Center of the circle.
    pub center: (f64, f64),
    /// Radius of the circle.
    pub radius: f64,
}

/// Returns the circle through the three points of a triangle.
///
/// Returns `None` when the points are collinear or degenerate.
pub fn circumcircle(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> Option<Circle> {
    // Translate so that `c` is the origin, which keeps the formula well conditioned.
    let (ax, ay) = (a.0 - c.0, a.1 - c.1);
    let (bx, by) = (b.0 - c.0, b.1 - c.1);
    let d = 2.0 * (ax * by - ay * bx);
    if d == 0.0 {
        return None;
    }
    let a2 = ax * ax + ay * ay;
    let b2 = bx * bx + by * by;
    let ux = (by * a2 - ay * b2) / d;
    let uy = (ax * b2 - bx * a2) / d;
    Some(Circle {
        center: (c.0 + ux, c.1 + uy),
        radius: ux.hypot(uy),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    #[test]
    fn right_triangle_center_is_hypotenuse_midpoint() {
        let c = circumcircle((0.0, 0.0), (4.0, 0.0), (0.0, 3.0)).expect("triangle");
        assert_close(c.center.0, 2.0);
        assert_close(c.center.1, 1.5);
        assert_close(c.radius, 2.5);
    }

    #[test]
    fn equilateral_triangle_radius() {
        let s = 3.0_f64.sqrt();
        let c = circumcircle((0.0, 0.0), (2.0, 0.0), (1.0, s)).expect("triangle");
        assert_close(c.center.0, 1.0);
        assert_close(c.center.1, s / 3.0);
        assert_close(c.radius, 2.0 / 3.0_f64.sqrt());
    }

    #[test]
    fn collinear_points_give_none() {
        assert!(circumcircle((0.0, 0.0), (1.0, 1.0), (2.0, 2.0)).is_none());
    }

    #[test]
    fn all_three_vertices_are_equidistant_from_center() {
        let pts = [(1.3, -0.7), (4.1, 2.2), (-2.5, 3.9)];
        let c = circumcircle(pts[0], pts[1], pts[2]).expect("triangle");
        for p in pts {
            let d = (p.0 - c.center.0).hypot(p.1 - c.center.1);
            assert_close(d, c.radius);
        }
    }

    #[test]
    fn identical_points_give_none() {
        assert!(circumcircle((1.0, 1.0), (1.0, 1.0), (1.0, 1.0)).is_none());
    }
}
