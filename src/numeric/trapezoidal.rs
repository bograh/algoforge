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
}
