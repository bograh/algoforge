//! Simpson's rule for numerical integration.

/// Approximates the integral of `f` over `[a, b]` with composite Simpson's rule
/// using `n` subintervals.
///
/// Returns `None` when `n` is zero or odd.
pub fn simpson<F>(_f: F, _a: f64, _b: f64, _n: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    todo!()
}
