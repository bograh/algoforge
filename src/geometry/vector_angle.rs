//! Angle between two 2D vectors.

/// A 2D vector as `(x, y)`.
type Vector = (f64, f64);

/// Vectors with a length at or below this are treated as zero.
const EPS: f64 = 1e-12;

/// Returns the unsigned angle between `a` and `b` in radians, in `[0, PI]`.
///
/// Returns `None` if either vector has zero length.
pub fn angle_between(a: Vector, b: Vector) -> Option<f64> {
    if a.0.hypot(a.1) <= EPS || b.0.hypot(b.1) <= EPS {
        return None;
    }
    let dot = a.0 * b.0 + a.1 * b.1;
    let cross = a.0 * b.1 - a.1 * b.0;
    Some(cross.abs().atan2(dot))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-9;

    #[test]
    fn perpendicular_vectors_are_right_angle() {
        let angle = angle_between((1.0, 0.0), (0.0, 1.0)).unwrap();
        assert!((angle - std::f64::consts::FRAC_PI_2).abs() < EPS);
    }

    #[test]
    fn opposite_vectors_are_straight_angle() {
        let angle = angle_between((1.0, 0.0), (-3.0, 0.0)).unwrap();
        assert!((angle - std::f64::consts::PI).abs() < EPS);
    }

    #[test]
    fn diagonal_is_quarter_turn() {
        let angle = angle_between((1.0, 0.0), (1.0, 1.0)).unwrap();
        assert!((angle - std::f64::consts::FRAC_PI_4).abs() < EPS);
    }

    #[test]
    fn same_direction_is_zero_regardless_of_length() {
        let angle = angle_between((2.0, 0.0), (5.0, 0.0)).unwrap();
        assert!(angle.abs() < EPS);
    }

    #[test]
    fn zero_vector_has_no_angle() {
        assert_eq!(angle_between((0.0, 0.0), (1.0, 0.0)), None);
        assert_eq!(angle_between((1.0, 0.0), (0.0, 0.0)), None);
    }

    #[test]
    fn angle_is_symmetric() {
        let a = (3.0, -1.0);
        let b = (-2.0, 4.0);
        let ab = angle_between(a, b).unwrap();
        let ba = angle_between(b, a).unwrap();
        assert!((ab - ba).abs() < EPS);
    }

    #[test]
    fn near_parallel_vectors_keep_precision() {
        // The true angle is 1e-9; acos(dot / norms) rounds it to zero.
        let angle = angle_between((1.0, 0.0), (1.0, 1e-9)).unwrap();
        assert!((angle - 1e-9).abs() < 1e-15);
    }
}
