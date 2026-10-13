//! Orientation of three points.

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
pub fn orientation(p: (f64, f64), q: (f64, f64), r: (f64, f64)) -> Orientation {
    orientation_with_eps(p, q, r, 0.0)
}

/// Like [`orientation`], but treats a cross product with magnitude at most
/// `eps` as collinear. Useful when coordinates carry floating-point noise.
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
