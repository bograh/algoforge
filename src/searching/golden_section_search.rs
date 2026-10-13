//! Golden section search.

/// Returns an approximate minimiser of the unimodal function `f` on `[lo, hi]`.
///
/// Returns NaN when the bounds are not finite or `lo > hi`, or when `tol` is not a
/// positive number, since the bracket could never shrink below it.
pub fn golden_section_search<F>(f: F, lo: f64, hi: f64, tol: f64) -> f64
where
    F: Fn(f64) -> f64,
{
    if !lo.is_finite() || !hi.is_finite() || lo > hi || tol.is_nan() || tol <= 0.0 {
        return f64::NAN;
    }
    // 1 / golden ratio.
    let inv_phi = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut a, mut b) = (lo, hi);
    let mut c = b - inv_phi * (b - a);
    let mut d = a + inv_phi * (b - a);
    let (mut fc, mut fd) = (f(c), f(d));
    while (b - a).abs() > tol {
        if fc < fd {
            // The minimum is in [a, d]; the old c becomes the new d.
            b = d;
            d = c;
            fd = fc;
            c = b - inv_phi * (b - a);
            fc = f(c);
        } else {
            // The minimum is in [c, b]; the old d becomes the new c.
            a = c;
            c = d;
            fc = fd;
            d = a + inv_phi * (b - a);
            fd = f(d);
        }
    }
    (a + b) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_minimum_of_a_parabola() {
        let x = golden_section_search(|x| (x - 2.0) * (x - 2.0), 0.0, 5.0, 1e-9);
        assert!((x - 2.0).abs() < 1e-6, "x = {x}");
    }

    #[test]
    fn minimum_near_the_left_and_right_ends() {
        let left = golden_section_search(|x| x * x + 1.0, -3.0, 3.0, 1e-9);
        assert!(left.abs() < 1e-6, "left = {left}");
        let right = golden_section_search(|x| -x, 0.0, 4.0, 1e-9);
        assert!((right - 4.0).abs() < 1e-6, "right = {right}");
    }

    #[test]
    fn handles_a_kink() {
        let x = golden_section_search(|x| (x - 1.5).abs() + 3.0, 0.0, 10.0, 1e-9);
        assert!((x - 1.5).abs() < 1e-6, "x = {x}");
    }

    #[test]
    fn shifted_cosine_minimum() {
        // cos has its minimum at pi on [2, 4].
        let x = golden_section_search(f64::cos, 2.0, 4.0, 1e-10);
        assert!((x - std::f64::consts::PI).abs() < 1e-6, "x = {x}");
    }
    #[test]
    fn invalid_input_returns_nan() {
        assert!(golden_section_search(|x| x, 2.0, 1.0, 1e-9).is_nan());
        assert!(golden_section_search(|x| x, 0.0, 1.0, 0.0).is_nan());
        assert!(golden_section_search(|x| x, f64::NAN, 1.0, 1e-9).is_nan());
        assert!(golden_section_search(|x| x, 0.0, f64::INFINITY, 1e-9).is_nan());
    }
}
