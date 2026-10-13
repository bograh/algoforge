//! Xorshift pseudo-random number generator.
//!
//! Marsaglia's xorshift generators update a nonzero 64-bit state with three
//! shift-and-xor steps: `x ^= x << 13; x ^= x >> 7; x ^= x << 17`. The triple
//! (13, 7, 17) is one of the full-period choices for 64 bits, so every nonzero
//! state is visited exactly once before the sequence repeats after `2^64 - 1`
//! outputs.
//!
//! The state must never be zero, because zero maps to zero. [`XorShift64::new`]
//! therefore replaces a zero seed with a fixed non-zero constant. The output is
//! fast and reproducible for simulations and tests, but it is not suitable for
//! cryptography: its outputs are linear over GF(2), so a few hundred values reveal
//! the state.
//!
//! - Time: O(1) per value
//! - Space: O(1)

/// Used in place of a zero seed, because an all-zero state never changes.
const FALLBACK_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// The 64-bit xorshift generator with shift triple (13, 7, 17).
///
/// # Examples
///
/// ```
/// use algoforge::numeric::xorshift::XorShift64;
///
/// let mut rng = XorShift64::new(1);
/// assert_eq!(rng.next_u64(), 1_082_269_761);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    /// Creates a generator with the given seed.
    ///
    /// Xorshift maps a zero state to itself forever, so a zero seed is replaced
    /// with a fixed non-zero constant.
    pub fn new(seed: u64) -> Self {
        let state = if seed == 0 { FALLBACK_SEED } else { seed };
        Self { state }
    }

    /// Advances the generator and returns the next 64-bit value.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Advances the generator and returns a value uniformly distributed in `[0, 1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::numeric::xorshift::XorShift64;
    ///
    /// let mut rng = XorShift64::new(42);
    /// let u = rng.next_unit();
    /// assert!((0.0..1.0).contains(&u));
    /// ```
    pub fn next_unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_value_from_seed_one() {
        // Hand-checked: 1 -> 8193 -> 8257 -> 8257 << 17 ^ 8257.
        let mut rng = XorShift64::new(1);
        assert_eq!(rng.next_u64(), 1_082_269_761);
    }

    #[test]
    fn same_seed_gives_same_sequence() {
        let mut a = XorShift64::new(777);
        let mut b = XorShift64::new(777);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn nonzero_seed_never_reaches_zero_in_a_short_run() {
        let mut rng = XorShift64::new(3);
        for _ in 0..10_000 {
            assert_ne!(rng.next_u64(), 0);
        }
    }

    #[test]
    fn unit_values_lie_in_half_open_interval() {
        let mut rng = XorShift64::new(11);
        for _ in 0..10_000 {
            assert!((0.0..1.0).contains(&rng.next_unit()));
        }
    }

    #[test]
    fn unit_values_have_roughly_the_right_mean() {
        let mut rng = XorShift64::new(5);
        let n = 100_000;
        let mean: f64 = (0..n).map(|_| rng.next_unit()).sum::<f64>() / n as f64;
        assert!((mean - 0.5).abs() < 0.01);
    }

    #[test]
    fn zero_seed_is_replaced_and_still_produces_values() {
        let mut rng = XorShift64::new(0);
        assert_ne!(rng.next_u64(), 0);
        assert_eq!(XorShift64::new(0), XorShift64::new(FALLBACK_SEED));
    }
}
