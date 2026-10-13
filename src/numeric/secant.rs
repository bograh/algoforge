//! Secant root finding.

/// Finds a root of `f` by the secant method, starting from two guesses.
///
/// Returns `None` if the iteration does not converge within `max_iter` steps.
pub fn secant<F>(mut f: F, x0: f64, x1: f64, tol: f64, max_iter: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    let (mut prev, mut curr) = (x0, x1);
    let mut f_prev = f(prev);
    for _ in 0..max_iter {
        let f_curr = f(curr);
        if f_curr.abs() < tol {
            return Some(curr);
        }
        let slope = (f_curr - f_prev) / (curr - prev);
        let next = curr - f_curr / slope;
        if (next - curr).abs() < tol {
            return Some(next);
        }
        prev = curr;
        f_prev = f_curr;
        curr = next;
    }
    None
}
