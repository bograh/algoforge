//! Newton-Raphson root finding.

/// Finds a root of `f` starting from `x0`, using its derivative `df`.
///
/// Returns `None` if the iteration does not converge within `max_iter` steps.
pub fn newton_raphson<F, D>(_f: F, _df: D, _x0: f64, _tol: f64, _max_iter: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
    D: FnMut(f64) -> f64,
{
    todo!()
}
