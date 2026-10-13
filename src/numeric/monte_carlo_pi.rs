//! Monte Carlo estimation of pi.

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
pub fn monte_carlo_pi(samples: usize, seed: u64) -> Option<f64> {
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
    Some(4.0 * inside as f64 / samples as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_samples_gives_none() {
        assert_eq!(monte_carlo_pi(0, 1), None);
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
}
