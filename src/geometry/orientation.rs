//! Orientation of three points.
//!
//! The orientation of `(p, q, r)` is the sign of the cross product
//! `(q - p) x (r - p)`. Positive means `r` is to the left of the directed line
//! `p -> q` (counter-clockwise turn), negative means it is to the right
//! (clockwise), and zero means the three points are collinear.
//!
//! - Time: O(1), a fixed handful of multiplications
//! - Space: O(1)

/// The turn made when walking from `p` to `q` and then to `r`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    /// `r` lies to the right of the directed line `p -> q`.
    Clockwise,
    /// `r` lies to the left of the directed line `p -> q`.
    CounterClockwise,
    /// The three points lie on one line.
    Collinear,
}

/// Classifies the turn formed by points `p`, `q` and `r`.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::orientation::{orientation, Orientation};
///
/// let turn = orientation((0.0, 0.0), (1.0, 0.0), (1.0, 1.0));
/// assert_eq!(turn, Orientation::CounterClockwise);
/// ```
pub fn orientation(p: (f64, f64), q: (f64, f64), r: (f64, f64)) -> Orientation {
    orientation_with_eps(p, q, r, 0.0)
}

/// Like [`orientation`], but treats a cross product with magnitude at most
/// `eps` as collinear. Useful when coordinates carry floating-point noise.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::orientation::{orientation_with_eps, Orientation};
///
/// let turn = orientation_with_eps((0.0, 0.0), (1.0, 0.0), (2.0, 1e-12), 1e-9);
/// assert_eq!(turn, Orientation::Collinear);
/// ```
pub fn orientation_with_eps(p: (f64, f64), q: (f64, f64), r: (f64, f64), eps: f64) -> Orientation {
    let cross = (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    if cross > eps {
        Orientation::CounterClockwise
    } else if cross < -eps {
        Orientation::Clockwise
    } else {
        Orientation::Collinear
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn left_turn_is_counter_clockwise() {
        let o = orientation((0.0, 0.0), (1.0, 0.0), (1.0, 1.0));
        assert_eq!(o, Orientation::CounterClockwise);
    }

    #[test]
    fn right_turn_is_clockwise() {
        let o = orientation((0.0, 0.0), (1.0, 0.0), (1.0, -1.0));
        assert_eq!(o, Orientation::Clockwise);
    }

    #[test]
    fn collinear_points() {
        let o = orientation((0.0, 0.0), (1.0, 1.0), (3.0, 3.0));
        assert_eq!(o, Orientation::Collinear);
    }

    #[test]
    fn swapping_last_two_flips_orientation() {
        let p = (0.0, 0.0);
        let q = (2.0, 1.0);
        let r = (1.0, 3.0);
        assert_eq!(orientation(p, q, r), Orientation::CounterClockwise);
        assert_eq!(orientation(p, r, q), Orientation::Clockwise);
    }

    #[test]
    fn repeated_point_is_collinear() {
        let o = orientation((1.0, 1.0), (1.0, 1.0), (5.0, 2.0));
        assert_eq!(o, Orientation::Collinear);
    }

    #[test]
    fn eps_absorbs_small_noise() {
        let p = (0.0, 0.0);
        let q = (1.0, 0.0);
        let r = (2.0, 1e-12);
        assert_eq!(orientation(p, q, r), Orientation::CounterClockwise);
        assert_eq!(orientation_with_eps(p, q, r, 1e-9), Orientation::Collinear);
    }
}
