//! Trapezoidal rule for numerical integration.

/// Approximates the integral of `f` over `[a, b]` with `n` equal trapezoids.
///
/// Returns `None` when `n` is zero.
pub fn trapezoidal<F>(_f: F, _a: f64, _b: f64, _n: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    todo!()
}
