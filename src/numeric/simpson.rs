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
}
