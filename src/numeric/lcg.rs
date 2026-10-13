//! Linear congruential pseudo-random number generator.
//!
//! An LCG advances a 64-bit state by `state = a * state + c (mod 2^64)` and returns
//! the new state. Because the modulus is a power of two, the low bits of the state
//! repeat with short periods, so this generator uses the high bits for output. The
//! constants `a = 6364136223846793005` and `c = 1442695040888963407` are Knuth's
//! MMIX multiplier and increment, which give the full period of `2^64` for the
//! state.
//!
//! This generator is fast and reproducible, which suits simulations and tests. It
//! is not suitable for cryptography, because the sequence is fully determined by
//! the seed and a few outputs reveal the state.
//!
//! - Time: O(1) per value, [`Lcg::next_below`] O(1) expected
//! - Space: O(1)

const MULTIPLIER: u64 = 6_364_136_223_846_793_005;
const INCREMENT: u64 = 1_442_695_040_888_963_407;

/// A 64-bit linear congruential generator with the MMIX constants.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::lcg::Lcg;
///
/// let mut rng = Lcg::new(42);
/// let first = rng.next_u64();
/// assert_eq!(Lcg::new(42).next_u64(), first);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lcg {
    state: u64,
}

impl Lcg {
    /// Creates a generator with the given seed.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Advances the generator and returns the next 64-bit value.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT);
        self.state
    }

    /// Advances the generator and returns a value uniformly distributed in `[0, 1)`.
    ///
    /// The top 53 bits are used so every result is exactly representable as an `f64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::numeric::lcg::Lcg;
    ///
    /// let mut rng = Lcg::new(1);
    /// let u = rng.next_unit();
    /// assert!((0.0..1.0).contains(&u));
    /// ```
    pub fn next_unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Returns a value uniformly distributed in `[0, bound)` with no modulo bias.
    ///
    /// Draws that fall in the incomplete final block of the 64-bit range are
    /// rejected and redrawn. Returns `None` if `bound` is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::numeric::lcg::Lcg;
    ///
    /// let mut rng = Lcg::new(9);
    /// assert!(rng.next_below(6).unwrap() < 6);
    /// assert_eq!(rng.next_below(0), None);
    /// ```
    pub fn next_below(&mut self, bound: u64) -> Option<u64> {
        if bound == 0 {
            return None;
        }
        // Number of 64-bit values that must be discarded so the rest split evenly.
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let r = self.next_u64();
            if r >= threshold {
                return Some(r % bound);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_value_from_zero_seed_is_the_increment() {
        let mut rng = Lcg::new(0);
        assert_eq!(rng.next_u64(), INCREMENT);
    }

    #[test]
    fn same_seed_gives_same_sequence() {
        let mut a = Lcg::new(12345);
        let mut b = Lcg::new(12345);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seeds_diverge() {
        assert_ne!(Lcg::new(1).next_u64(), Lcg::new(2).next_u64());
    }

    #[test]
    fn unit_values_lie_in_half_open_interval() {
        let mut rng = Lcg::new(7);
        for _ in 0..10_000 {
            let u = rng.next_unit();
            assert!((0.0..1.0).contains(&u));
        }
    }

    #[test]
    fn unit_values_have_roughly_the_right_mean() {
        let mut rng = Lcg::new(99);
        let n = 100_000;
        let mean: f64 = (0..n).map(|_| rng.next_unit()).sum::<f64>() / n as f64;
        assert!((mean - 0.5).abs() < 0.01);
    }

    #[test]
    fn zero_bound_gives_none() {
        assert_eq!(Lcg::new(1).next_below(0), None);
    }

    #[test]
    fn bounded_values_stay_in_range() {
        let mut rng = Lcg::new(3);
        for _ in 0..10_000 {
            assert!(rng.next_below(10).unwrap() < 10);
        }
        assert_eq!(Lcg::new(5).next_below(1), Some(0));
    }

    #[test]
    fn bounded_values_are_roughly_uniform() {
        let mut rng = Lcg::new(2024);
        let mut counts = [0usize; 6];
        for _ in 0..60_000 {
            counts[rng.next_below(6).unwrap() as usize] += 1;
        }
        for &c in &counts {
            assert!((9_000..11_000).contains(&c), "bucket count {c}");
        }
    }
}
