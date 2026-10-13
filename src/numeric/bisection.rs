//! Bisection root finding.
//!
//! Given a bracket `[a, b]` where `f(a)` and `f(b)` have opposite signs, the
//! continuous function must cross zero somewhere inside. Bisection evaluates the
//! midpoint and keeps the half that still brackets a sign change, halving the
//! interval each step. It is slow (linear convergence, one bit per step) but
//! needs only continuity and a sign change, never a derivative.
//!
//! - Time: O(log((b - a) / tol)) evaluations of `f`
//! - Space: O(1)

/// Finds a root of `f` inside the interval `[a, b]` by bisection.
///
/// The bounds may be given in either order. Returns `None` if `f` does not
/// change sign on the interval, or if `max_iter` halvings are not enough to
/// shrink the bracket below `tol`.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::bisection::bisection;
///
/// let root = bisection(|x| x * x - 2.0, 0.0, 2.0, 1e-12, 200).unwrap();
/// assert!((root - 2f64.sqrt()).abs() < 1e-9);
///
/// // No sign change on [1, 2] for x^2 + 1, so there is no bracketed root.
/// assert_eq!(bisection(|x| x * x + 1.0, 1.0, 2.0, 1e-12, 200), None);
/// ```
pub fn bisection<F>(mut f: F, a: f64, b: f64, tol: f64, max_iter: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    let (mut a, mut b) = if a <= b { (a, b) } else { (b, a) };
    let mut fa = f(a);
    let fb = f(b);
    if fa == 0.0 {
        return Some(a);
    }
    if fb == 0.0 {
        return Some(b);
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_square_root_of_two() {
        let r = bisection(|x| x * x - 2.0, 0.0, 2.0, 1e-12, 200).unwrap();
        assert!((r - 2f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn finds_root_of_cosine() {
        let r = bisection(f64::cos, 0.0, 3.0, 1e-12, 200).unwrap();
        assert!((r - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    }

    #[test]
    fn no_sign_change_gives_none() {
        assert_eq!(bisection(|x| x * x + 1.0, -1.0, 1.0, 1e-12, 100), None);
    }

    #[test]
    fn exact_root_at_endpoint() {
        assert_eq!(bisection(|x| x - 1.0, 1.0, 5.0, 1e-12, 100), Some(1.0));
        assert_eq!(bisection(|x| x - 5.0, 1.0, 5.0, 1e-12, 100), Some(5.0));
    }

    #[test]
    fn iteration_limit_gives_none() {
        assert_eq!(bisection(|x| x * x - 2.0, 0.0, 2.0, 1e-15, 3), None);
    }

    #[test]
    fn reversed_bounds_are_accepted() {
        let r = bisection(|x| x * x - 2.0, 2.0, 0.0, 1e-12, 200).unwrap();
        assert!((r - 2f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn works_with_closure_state() {
        let mut calls = 0;
        let r = bisection(
            |x| {
                calls += 1;
                x - 0.25
            },
            0.0,
            1.0,
            1e-10,
            100,
        )
        .unwrap();
        assert!((r - 0.25).abs() < 1e-9);
        assert!(calls > 1);
    }
}
