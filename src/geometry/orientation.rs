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
pub fn orientation(_p: (f64, f64), _q: (f64, f64), _r: (f64, f64)) -> Orientation {
    todo!()
}
