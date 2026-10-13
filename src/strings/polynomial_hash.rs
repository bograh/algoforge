//! Polynomial rolling hash with O(1) substring hashes.

/// Prefix hashes of a byte string under a polynomial hash modulo `modulus`.
#[derive(Debug, Clone)]
pub struct PolynomialHash {
    modulus: u64,
    prefix: Vec<u64>,
    powers: Vec<u64>,
}

impl PolynomialHash {
    /// Hashes every prefix of `data` with `base` modulo `modulus`.
    ///
    /// Returns `None` unless `modulus >= 2` and `base < modulus`.
    pub fn new(_data: &[u8], _base: u64, _modulus: u64) -> Option<Self> {
        todo!()
    }

    /// Hash of `data[start..end]`, or `None` if the range is invalid.
    pub fn substring_hash(&self, _start: usize, _end: usize) -> Option<u64> {
        todo!()
    }
}
