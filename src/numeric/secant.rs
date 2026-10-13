//! Secant root finding.

/// Finds a root of `f` by the secant method, starting from two guesses.
///
/// Returns `None` if the two secant points coincide (flat secant), an iterate
/// becomes non-finite, or the iteration does not converge within `max_iter`
/// steps.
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
        let denom = f_curr - f_prev;
        if denom == 0.0 || !denom.is_finite() {
            return None;
        }
        let next = curr - f_curr * (curr - prev) / denom;
        if !next.is_finite() {
            return None;
        }
        if (next - curr).abs() <= tol * next.abs().max(1.0) {
            return Some(next);
        }
        prev = curr;
        f_prev = f_curr;
        curr = next;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_square_root_of_two() {
        let r = secant(|x| x * x - 2.0, 1.0, 2.0, 1e-12, 100).unwrap();
        assert!((r - 2f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn finds_root_of_cosine_minus_x() {
        let r = secant(|x| x.cos() - x, 0.0, 1.0, 1e-12, 100).unwrap();
        assert!((r - 0.739_085_133_215_160_6).abs() < 1e-9);
    }

    #[test]
    fn exact_guess_returns_immediately() {
        assert_eq!(secant(|x| x - 4.0, 5.0, 4.0, 1e-12, 1), Some(4.0));
    }

    #[test]
    fn iteration_limit_gives_none() {
        assert_eq!(secant(|x| x * x - 2.0, 1.0, 2.0, 1e-15, 1), None);
    }

    #[test]
    fn linear_function_converges_in_one_step() {
        let r = secant(|x| 3.0 * x - 9.0, 0.0, 1.0, 1e-12, 5).unwrap();
        assert!((r - 3.0).abs() < 1e-12);
    }

    #[test]
    fn flat_secant_gives_none() {
        // Both guesses give the same function value, so the secant is horizontal.
        assert_eq!(secant(|_| 1.0, 0.0, 1.0, 1e-12, 10), None);
    }

    #[test]
    fn equal_guesses_give_none() {
        assert_eq!(secant(|x| x * x - 2.0, 1.0, 1.0, 1e-12, 10), None);
    }
}
