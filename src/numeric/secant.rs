//! Secant root finding.

/// Finds a root of `f` by the secant method, starting from two guesses.
///
/// Returns `None` if the iteration does not converge within `max_iter` steps.
pub fn secant<F>(_f: F, _x0: f64, _x1: f64, _tol: f64, _max_iter: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    todo!()
}
