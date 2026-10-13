//! Newton-Raphson root finding.
//!
//! Solves `f(x) = 0` by repeatedly following the tangent line at the current
//! iterate: `x <- x - f(x) / f'(x)`. Near a simple root the number of correct
//! digits roughly doubles each step, but the method needs a derivative, a
//! reasonable starting guess, and can diverge or stall for poor starts.
//!
//! The iteration stops when the residual `|f(x)|` or the relative step size is
//! below `tol`. Returns `None` on a vanishing derivative, non-finite iterates,
//! or when `max_iter` is exhausted.
//!
//! - Time: O(k) evaluations of `f` and `f'`, where k is the iteration count
//! - Space: O(1)

/// Finds a root of `f` starting from `x0`, using its derivative `df`.
///
/// Returns `None` if the derivative vanishes, the iterates stop being finite,
/// or the iteration does not converge within `max_iter` steps.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::newton_raphson::newton_raphson;
///
/// let root = newton_raphson(|x| x * x - 2.0, |x| 2.0 * x, 1.0, 1e-12, 50).unwrap();
/// assert!((root - 2f64.sqrt()).abs() < 1e-9);
/// ```
pub fn newton_raphson<F, D>(mut f: F, mut df: D, x0: f64, tol: f64, max_iter: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
    D: FnMut(f64) -> f64,
{
    let mut x = x0;
    if !x.is_finite() {
        return None;
    }
    for _ in 0..max_iter {
        let fx = f(x);
        if fx.abs() < tol {
            return Some(x);
        }
        let slope = df(x);
        if slope == 0.0 || !slope.is_finite() {
            return None;
        }
        let next = x - fx / slope;
        if !next.is_finite() {
            return None;
        }
        if (next - x).abs() <= tol * next.abs().max(1.0) {
            return Some(next);
        }
        x = next;
    }
    None
}

/// Runs [`newton_raphson`] from each starting point in turn and returns the
/// first root found, which is handy when a good initial guess is unknown.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::newton_raphson::newton_raphson_multistart;
///
/// // The derivative is zero at x = 0, so that start fails and x = 3 wins.
/// let root = newton_raphson_multistart(|x| x * x - 4.0, |x| 2.0 * x, &[0.0, 3.0], 1e-12, 50);
/// assert!((root.unwrap() - 2.0).abs() < 1e-9);
/// ```
pub fn newton_raphson_multistart<F, D>(
    mut f: F,
    mut df: D,
    starts: &[f64],
    tol: f64,
    max_iter: usize,
) -> Option<f64>
where
    F: FnMut(f64) -> f64,
    D: FnMut(f64) -> f64,
{
    starts
        .iter()
        .find_map(|&x0| newton_raphson(&mut f, &mut df, x0, tol, max_iter))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_square_root_of_two() {
        let r = newton_raphson(|x| x * x - 2.0, |x| 2.0 * x, 1.0, 1e-12, 50).unwrap();
        assert!((r - 2f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn finds_cube_root_of_ten() {
        let r = newton_raphson(|x| x.powi(3) - 10.0, |x| 3.0 * x * x, 2.0, 1e-12, 50).unwrap();
        assert!((r - 10f64.cbrt()).abs() < 1e-9);
    }

    #[test]
    fn starting_on_root_returns_immediately() {
        let r = newton_raphson(|x| x - 3.0, |_| 1.0, 3.0, 1e-12, 1).unwrap();
        assert_eq!(r, 3.0);
    }

    #[test]
    fn zero_derivative_gives_none() {
        assert_eq!(
            newton_raphson(|x| x * x + 1.0, |_| 0.0, 1.0, 1e-12, 10),
            None
        );
    }

    #[test]
    fn iteration_limit_gives_none() {
        // cos(x) - x has a root near 0.739, but one step is not enough.
        let r = newton_raphson(|x| x.cos() - x, |x| -x.sin() - 1.0, 1.0, 1e-15, 1);
        assert_eq!(r, None);
    }

    #[test]
    fn divergence_to_infinity_gives_none() {
        // f(x) = atan(x) has no root at 0 that Newton can reach from 2.0.
        let r = newton_raphson(f64::atan, |x| 1.0 / (1.0 + x * x), 2.0, 1e-12, 100);
        assert_eq!(r, None);
    }

    #[test]
    fn non_finite_start_gives_none() {
        assert_eq!(newton_raphson(|x| x, |_| 1.0, f64::NAN, 1e-12, 10), None);
    }

    #[test]
    fn multistart_skips_failing_starts() {
        // Starting at 0 the derivative is zero, so the second start must win.
        let r = newton_raphson_multistart(|x| x * x - 4.0, |x| 2.0 * x, &[0.0, 3.0], 1e-12, 50);
        assert!((r.unwrap() - 2.0).abs() < 1e-9);
    }
}
