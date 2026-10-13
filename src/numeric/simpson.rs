//! Simpson's rule for numerical integration.

/// Approximates the integral of `f` over `[a, b]` with composite Simpson's rule
/// using `n` subintervals.
///
/// Returns `None` when `n` is zero or odd.
pub fn simpson<F>(mut f: F, a: f64, b: f64, n: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    if n == 0 || n % 2 == 1 {
        return None;
    }
    let h = (b - a) / n as f64;
    let mut sum = f(a) + f(b);
    for i in 1..n {
        let weight = if i % 2 == 1 { 4.0 } else { 2.0 };
        sum += weight * f(a + i as f64 * h);
    }
    Some(sum * h / 3.0)
}
