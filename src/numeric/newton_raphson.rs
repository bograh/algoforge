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
}
