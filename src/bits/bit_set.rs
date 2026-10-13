//! Bit set.

/// A fixed-capacity set of indices `0..capacity`, stored as packed 64-bit words.
pub struct BitSet {
    _capacity: usize,
}

impl BitSet {
    /// Creates an empty set that can hold the indices `0..capacity`.
    pub fn new(_capacity: usize) -> Self {
        todo!()
    }
}
