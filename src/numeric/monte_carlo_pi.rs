//! Monte Carlo estimation of pi.
//!
//! Pick points uniformly in the unit square. The chance that a point also lies in
//! the quarter disc of radius one is `pi / 4`, so the fraction of points that land
//! inside estimates `pi / 4`, and four times that fraction estimates pi. The
//! fraction is a binomial proportion, so its standard error is
//! `sqrt(p (1 - p) / n)`, which shrinks like `1 / sqrt(n)`. Getting one more digit
//! of accuracy therefore costs about a hundred times as many samples.
//!
//! The random numbers come from a small local linear congruential generator, so
//! the same seed always gives the same estimate and tests stay deterministic. The
//! generator is not suitable for cryptography, only for this kind of sampling.
//!
//! - Time: O(samples)
//! - Space: O(1)

/// A small linear congruential generator, so results depend only on the seed.
struct Lcg(u64);

impl Lcg {
    const MULTIPLIER: u64 = 6_364_136_223_846_793_005;
    const INCREMENT: u64 = 1_442_695_040_888_963_407;

    /// Returns the next value uniformly distributed in `[0, 1)`.
    fn next_unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(Self::MULTIPLIER)
            .wrapping_add(Self::INCREMENT);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Estimates pi from `samples` random points in the unit square, using a
/// generator seeded with `seed`. Returns `None` if `samples` is zero.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::monte_carlo_pi::monte_carlo_pi;
///
/// let estimate = monte_carlo_pi(100_000, 7).unwrap();
/// assert!((estimate - std::f64::consts::PI).abs() < 0.05);
/// assert_eq!(monte_carlo_pi(0, 7), None);
/// ```
pub fn monte_carlo_pi(samples: usize, seed: u64) -> Option<f64> {
    monte_carlo_pi_with_error(samples, seed).map(|estimate| estimate.value)
}

/// A Monte Carlo estimate of pi together with its standard error.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PiEstimate {
    /// The estimated value of pi.
    pub value: f64,
    /// Estimated standard error of `value`, from the binomial variance of the hit count.
    pub standard_error: f64,
}

/// Estimates pi like [`monte_carlo_pi`] and also reports the standard error,
/// so callers can judge how precise the estimate is.
///
/// Returns `None` if `samples` is zero.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::monte_carlo_pi::monte_carlo_pi_with_error;
///
/// let e = monte_carlo_pi_with_error(100_000, 7).unwrap();
/// assert!(e.standard_error < 0.01);
/// ```
pub fn monte_carlo_pi_with_error(samples: usize, seed: u64) -> Option<PiEstimate> {
    if samples == 0 {
        return None;
    }
    let mut rng = Lcg(seed);
    let inside = (0..samples)
        .filter(|_| {
            let x = rng.next_unit();
            let y = rng.next_unit();
            x * x + y * y <= 1.0
        })
        .count();
    let n = samples as f64;
    let p = inside as f64 / n;
    Some(PiEstimate {
        value: 4.0 * p,
        standard_error: 4.0 * (p * (1.0 - p) / n).sqrt(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_samples_gives_none() {
        assert_eq!(monte_carlo_pi(0, 1), None);
        assert_eq!(monte_carlo_pi_with_error(0, 1), None);
    }

    #[test]
    fn same_seed_gives_same_estimate() {
        assert_eq!(monte_carlo_pi(5_000, 42), monte_carlo_pi(5_000, 42));
    }

    #[test]
    fn different_seeds_give_different_estimates() {
        assert_ne!(monte_carlo_pi(5_000, 1), monte_carlo_pi(5_000, 2));
    }

    #[test]
    fn estimate_is_close_to_pi() {
        let estimate = monte_carlo_pi(200_000, 2024).unwrap();
        assert!((estimate - std::f64::consts::PI).abs() < 0.02);
    }

    #[test]
    fn estimate_is_a_multiple_of_four_over_samples() {
        let n = 1_000;
        let estimate = monte_carlo_pi(n, 7).unwrap();
        let inside = estimate * n as f64 / 4.0;
        assert!((inside - inside.round()).abs() < 1e-9);
    }

    #[test]
    fn single_sample_is_zero_or_four() {
        let estimate = monte_carlo_pi(1, 99).unwrap();
        assert!(estimate == 0.0 || estimate == 4.0);
    }

    #[test]
    fn error_matches_the_true_deviation_scale() {
        let e = monte_carlo_pi_with_error(200_000, 2024).unwrap();
        // The estimate should be within about four standard errors of pi.
        assert!((e.value - std::f64::consts::PI).abs() < 4.0 * e.standard_error);
        assert!(e.standard_error > 0.0 && e.standard_error < 0.01);
    }

    #[test]
    fn error_is_zero_when_every_point_hits() {
        // With one sample, p is 0 or 1, so the binomial standard error vanishes.
        let e = monte_carlo_pi_with_error(1, 99).unwrap();
        assert_eq!(e.standard_error, 0.0);
    }
}
