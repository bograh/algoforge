//! Bisection root finding.

/// Finds a root of `f` inside the interval `[a, b]` by bisection.
///
/// Returns `None` if `f` does not change sign on the interval.
pub fn bisection<F>(_f: F, _a: f64, _b: f64, _tol: f64, _max_iter: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    todo!()
}
