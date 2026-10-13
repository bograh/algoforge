//! Trapezoidal rule for numerical integration.

/// Approximates the integral of `f` over `[a, b]` with `n` equal trapezoids.
///
/// Returns `None` when `n` is zero.
pub fn trapezoidal<F>(mut f: F, a: f64, b: f64, n: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    if n == 0 {
        return None;
    }
    let h = (b - a) / n as f64;
    let interior: f64 = (1..n).map(|i| f(a + i as f64 * h)).sum();
    Some(h * (0.5 * (f(a) + f(b)) + interior))
}
