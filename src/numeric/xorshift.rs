//! Xorshift pseudo-random number generator.

/// The 64-bit xorshift generator with shift triple (13, 7, 17).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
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
