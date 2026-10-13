//! Simpson's rule for numerical integration.
//!
//! The integrand is approximated on each pair of subintervals by the parabola
//! through its three values at the ends and midpoint. Summing the exact areas
//! under those parabolas gives the composite rule
//! `h/3 * (f(x_0) + 4 f(x_1) + 2 f(x_2) + ... + 4 f(x_{n-1}) + f(x_n))`, with `n`
//! even and `h = (b - a) / n`. The rule is exact for polynomials up to degree
//! three, and its error is `-(b - a) h^4 f''''(xi) / 180`.
//!
//! [`adaptive_simpson`] compares one panel with its two halves and recurses only
//! where they disagree, spending evaluations where the integrand is hard.
//!
//! - Time: O(n) evaluations of `f` for the fixed rule, O(k) for the adaptive one
//! - Space: O(1) fixed, O(depth) recursion for the adaptive rule

/// Approximates the integral of `f` over `[a, b]` with composite Simpson's rule
/// using `n` subintervals.
///
/// Returns `None` when `n` is zero or odd. Reversed bounds give the negated
/// integral.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::simpson::simpson;
///
/// // Exact for cubics: the integral of x^3 over [0, 2] is 4.
/// let area = simpson(|x| x * x * x, 0.0, 2.0, 2).unwrap();
/// assert!((area - 4.0).abs() < 1e-12);
/// assert_eq!(simpson(|x| x, 0.0, 1.0, 3), None);
/// ```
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

/// One Simpson panel over `[a, b]` with known endpoint and midpoint values.
#[derive(Clone, Copy)]
struct Panel {
    a: f64,
    b: f64,
    fa: f64,
    fm: f64,
    fb: f64,
}

impl Panel {
    fn estimate(&self) -> f64 {
        (self.b - self.a) / 6.0 * (self.fa + 4.0 * self.fm + self.fb)
    }
}

/// Adaptively integrates `f` over `[a, b]` to absolute tolerance `tol`.
///
/// Panels are split recursively until the difference between one panel and its
/// two halves is small. Returns `None` for non-finite bounds or a tolerance that
/// is not a positive number.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::simpson::adaptive_simpson;
///
/// // The integral of 1 / (1 + x^2) over [0, 1] is pi / 4.
/// let area = adaptive_simpson(|x| 1.0 / (1.0 + x * x), 0.0, 1.0, 1e-10).unwrap();
/// assert!((area - std::f64::consts::FRAC_PI_4).abs() < 1e-8);
/// ```
pub fn adaptive_simpson<F>(mut f: F, a: f64, b: f64, tol: f64) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    if !a.is_finite() || !b.is_finite() || tol.is_nan() || tol <= 0.0 {
        return None;
    }
    let fa = f(a);
    let fb = f(b);
    let fm = f((a + b) / 2.0);
    let whole = Panel { a, b, fa, fm, fb };
    Some(refine(&mut f, whole, whole.estimate(), tol, 50))
}

fn refine<F>(f: &mut F, panel: Panel, whole: f64, tol: f64, depth: u32) -> f64
where
    F: FnMut(f64) -> f64,
{
    let m = (panel.a + panel.b) / 2.0;
    let flm = f((panel.a + m) / 2.0);
    let frm = f((m + panel.b) / 2.0);
    let left = Panel {
        a: panel.a,
        b: m,
        fa: panel.fa,
        fm: flm,
        fb: panel.fm,
    };
    let right = Panel {
        a: m,
        b: panel.b,
        fa: panel.fm,
        fm: frm,
        fb: panel.fb,
    };
    let (left_est, right_est) = (left.estimate(), right.estimate());
    let delta = left_est + right_est - whole;
    if depth == 0 || delta.abs() <= 15.0 * tol {
        return left_est + right_est + delta / 15.0;
    }
    refine(f, left, left_est, tol / 2.0, depth - 1)
        + refine(f, right, right_est, tol / 2.0, depth - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_or_odd_interval_count_gives_none() {
        assert_eq!(simpson(|x| x, 0.0, 1.0, 0), None);
        assert_eq!(simpson(|x| x, 0.0, 1.0, 3), None);
    }

    #[test]
    fn exact_for_cubics() {
        // Simpson's rule integrates cubics exactly: the integral of x^3 over [0, 2] is 4.
        let v = simpson(|x| x * x * x, 0.0, 2.0, 2).unwrap();
        assert!((v - 4.0).abs() < 1e-12);
    }

    #[test]
    fn integrates_quartic_with_small_error() {
        let v = simpson(|x| x.powi(4), 0.0, 1.0, 10).unwrap();
        assert!((v - 0.2).abs() < 1e-4);
    }

    #[test]
    fn integrates_sine_over_half_period() {
        let v = simpson(f64::sin, 0.0, std::f64::consts::PI, 200).unwrap();
        assert!((v - 2.0).abs() < 1e-8);
    }

    #[test]
    fn reversed_bounds_negate_the_integral() {
        let forward = simpson(|x| x * x, 0.0, 2.0, 16).unwrap();
        let backward = simpson(|x| x * x, 2.0, 0.0, 16).unwrap();
        assert!((forward + backward).abs() < 1e-12);
    }

    #[test]
    fn more_intervals_reduce_error() {
        let exact = (1.0_f64).exp() - 1.0;
        let coarse = (simpson(f64::exp, 0.0, 1.0, 2).unwrap() - exact).abs();
        let fine = (simpson(f64::exp, 0.0, 1.0, 20).unwrap() - exact).abs();
        assert!(fine < coarse);
    }

    #[test]
    fn adaptive_matches_exponential_integral() {
        let v = adaptive_simpson(f64::exp, 0.0, 1.0, 1e-10).unwrap();
        assert!((v - (1.0_f64.exp() - 1.0)).abs() < 1e-9);
    }

    #[test]
    fn adaptive_handles_peaked_integrand() {
        // The integral of 1 / (1 + x^2) over [0, 1] is pi / 4.
        let v = adaptive_simpson(|x| 1.0 / (1.0 + x * x), 0.0, 1.0, 1e-10).unwrap();
        assert!((v - std::f64::consts::FRAC_PI_4).abs() < 1e-8);
    }

    #[test]
    fn adaptive_rejects_bad_input() {
        assert_eq!(adaptive_simpson(|x| x, 0.0, 1.0, 0.0), None);
        assert_eq!(adaptive_simpson(|x| x, 0.0, 1.0, f64::NAN), None);
        assert_eq!(adaptive_simpson(|x| x, f64::INFINITY, 1.0, 1e-9), None);
    }
}
