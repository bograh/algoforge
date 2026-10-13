//! Angle between two 2D vectors.

/// A 2D vector as `(x, y)`.
type Vector = (f64, f64);

/// Vectors with a length at or below this are treated as zero.
const EPS: f64 = 1e-12;

/// Returns the unsigned angle between `a` and `b` in radians, in `[0, PI]`.
///
/// Returns `None` if either vector has zero length.
pub fn angle_between(a: Vector, b: Vector) -> Option<f64> {
    let norm_a = a.0.hypot(a.1);
    let norm_b = b.0.hypot(b.1);
    if norm_a <= EPS || norm_b <= EPS {
        return None;
    }
    let dot = a.0 * b.0 + a.1 * b.1;
    let cos = (dot / (norm_a * norm_b)).clamp(-1.0, 1.0);
    Some(cos.acos())
}
