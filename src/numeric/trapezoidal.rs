//! Trapezoidal rule for numerical integration.
//!
//! The integrand is sampled at `n + 1` equally spaced points. Each neighbouring
//! pair is joined by a straight segment, and the area under the chord is added
//! up: `h * (f(a)/2 + f(x_1) + ... + f(x_{n-1}) + f(b)/2)` with `h = (b - a) / n`.
//! For a twice-differentiable integrand the error is
//! `-(b - a) h^2 f''(xi) / 12`, so doubling `n` cuts the error by about four.
//!
//! [`trapezoidal_to_tolerance`] uses that property to double `n` until the
//! estimate stops moving.
//!
//! - Time: O(n) evaluations of `f`
//! - Space: O(1)

/// Approximates the integral of `f` over `[a, b]` with `n` equal trapezoids.
///
/// Returns `None` when `n` is zero or a bound is not finite. Reversed bounds
/// give the negated integral.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::trapezoidal::trapezoidal;
///
/// // Exact for linear integrands: the integral of 2x + 1 over [0, 3] is 12.
/// let area = trapezoidal(|x| 2.0 * x + 1.0, 0.0, 3.0, 1).unwrap();
/// assert!((area - 12.0).abs() < 1e-12);
/// assert_eq!(trapezoidal(|x| x, 0.0, 1.0, 0), None);
/// ```
pub fn trapezoidal<F>(mut f: F, a: f64, b: f64, n: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    if n == 0 || !a.is_finite() || !b.is_finite() {
        return None;
    }
    let h = (b - a) / n as f64;
    let interior: f64 = (1..n).map(|i| f(a + i as f64 * h)).sum();
    Some(h * (0.5 * (f(a) + f(b)) + interior))
}

/// Doubles the number of trapezoids until two successive estimates differ by
/// less than `tol`, and returns the finer estimate.
///
/// Returns `None` if the bounds are not finite or the estimate has not settled
/// after `max_doublings` doublings (starting from one trapezoid).
///
/// # Examples
///
/// ```
/// use algoforge::numeric::trapezoidal::trapezoidal_to_tolerance;
///
/// let area = trapezoidal_to_tolerance(|x| x * x, 0.0, 1.0, 1e-9, 30).unwrap();
/// assert!((area - 1.0 / 3.0).abs() < 1e-8);
/// ```
pub fn trapezoidal_to_tolerance<F>(
    mut f: F,
    a: f64,
    b: f64,
    tol: f64,
    max_doublings: u32,
) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    let mut n = 1usize;
    let mut previous = trapezoidal(&mut f, a, b, n)?;
    for _ in 0..max_doublings {
        n *= 2;
        let current = trapezoidal(&mut f, a, b, n)?;
        if (current - previous).abs() < tol {
            return Some(current);
        }
        previous = current;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_intervals_gives_none() {
        assert_eq!(trapezoidal(|x| x, 0.0, 1.0, 0), None);
    }

    #[test]
    fn exact_for_linear_functions() {
        // The integral of 2x + 1 over [0, 3] is 9 + 3 = 12.
        let v = trapezoidal(|x| 2.0 * x + 1.0, 0.0, 3.0, 1).unwrap();
        assert!((v - 12.0).abs() < 1e-12);
    }

    #[test]
    fn integrates_square_over_unit_interval() {
        let v = trapezoidal(|x| x * x, 0.0, 1.0, 1000).unwrap();
        assert!((v - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn integrates_sine_over_half_period() {
        let v = trapezoidal(f64::sin, 0.0, std::f64::consts::PI, 2000).unwrap();
        assert!((v - 2.0).abs() < 1e-6);
    }

    #[test]
    fn reversed_bounds_negate_the_integral() {
        let forward = trapezoidal(|x| x * x, 0.0, 2.0, 100).unwrap();
        let backward = trapezoidal(|x| x * x, 2.0, 0.0, 100).unwrap();
        assert!((forward + backward).abs() < 1e-12);
    }

    #[test]
    fn accepts_closure_with_state() {
        let mut evaluations = 0usize;
        let _ = trapezoidal(
            |x| {
                evaluations += 1;
                x
            },
            0.0,
            1.0,
            10,
        );
        assert_eq!(evaluations, 11);
    }

    #[test]
    fn non_finite_bounds_give_none() {
        assert_eq!(trapezoidal(|x| x, f64::NAN, 1.0, 10), None);
    }

    #[test]
    fn tolerance_driver_converges() {
        let v = trapezoidal_to_tolerance(|x| x * x, 0.0, 1.0, 1e-9, 30).unwrap();
        assert!((v - 1.0 / 3.0).abs() < 1e-8);
    }

    #[test]
    fn tolerance_driver_gives_up_when_budget_is_small() {
        assert_eq!(
            trapezoidal_to_tolerance(|x| x * x, 0.0, 1.0, 1e-15, 2),
            None
        );
    }
}
