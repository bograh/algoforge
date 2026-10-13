//! Newton-Raphson root finding.

/// Finds a root of `f` starting from `x0`, using its derivative `df`.
///
/// Returns `None` if the iteration does not converge within `max_iter` steps.
pub fn newton_raphson<F, D>(mut f: F, mut df: D, x0: f64, tol: f64, max_iter: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
    D: FnMut(f64) -> f64,
{
    let mut x = x0;
    for _ in 0..max_iter {
        let fx = f(x);
        if fx.abs() < tol {
            return Some(x);
        }
        let slope = df(x);
        if slope == 0.0 {
            return None;
        }
        let next = x - fx / slope;
        if (next - x).abs() < tol {
            return Some(next);
        }
        x = next;
    }
    None
}
