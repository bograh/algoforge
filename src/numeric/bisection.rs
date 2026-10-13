//! Bisection root finding.

/// Finds a root of `f` inside the interval `[a, b]` by bisection.
///
/// Returns `None` if `f` does not change sign on the interval.
pub fn bisection<F>(mut f: F, mut a: f64, mut b: f64, tol: f64, max_iter: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    let mut fa = f(a);
    let fb = f(b);
    if fa * fb > 0.0 {
        return None;
    }
    for _ in 0..max_iter {
        let mid = a + (b - a) / 2.0;
        let fm = f(mid);
        if fm == 0.0 || (b - a) / 2.0 < tol {
            return Some(mid);
        }
        if fa * fm < 0.0 {
            b = mid;
        } else {
            a = mid;
            fa = fm;
        }
    }
    None
}
