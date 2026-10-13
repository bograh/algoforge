//! Linear congruential pseudo-random number generator.

/// A 64-bit linear congruential generator with the MMIX constants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lcg {
    state: u64,
}

impl Lcg {
    /// Creates a generator with the given seed.
    pub fn new(_seed: u64) -> Self {
        todo!()
    }

    /// Advances the generator and returns the next 64-bit value.
    pub fn next_u64(&mut self) -> u64 {
        todo!()
    }

    /// Advances the generator and returns a value uniformly distributed in `[0, 1)`.
    pub fn next_unit(&mut self) -> f64 {
        todo!()
    }
}
