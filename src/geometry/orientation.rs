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
    let cross = (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    if cross > 0.0 {
        Orientation::CounterClockwise
    } else if cross < 0.0 {
        Orientation::Clockwise
    } else {
        Orientation::Collinear
    }
}
