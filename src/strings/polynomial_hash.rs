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
    pub fn new(data: &[u8], base: u64, modulus: u64) -> Option<Self> {
        if modulus < 2 || base >= modulus {
            return None;
        }
        let mut prefix = Vec::with_capacity(data.len() + 1);
        let mut powers = Vec::with_capacity(data.len() + 1);
        let mut hash = 0;
        let mut power = 1;
        prefix.push(hash);
        powers.push(power);
        for &byte in data {
            // Shift each byte by one so that 0x00 still changes the hash.
            hash = combine(hash, base, u64::from(byte) + 1, modulus);
            power = mul_mod(power, base, modulus);
            prefix.push(hash);
            powers.push(power);
        }
        Some(Self {
            modulus,
            prefix,
            powers,
        })
    }

    /// Hash of `data[start..end]`, or `None` if the range is invalid.
    pub fn substring_hash(&self, start: usize, end: usize) -> Option<u64> {
        if start > end || end >= self.prefix.len() {
            return None;
        }
        let m = u128::from(self.modulus);
        let scaled = u128::from(self.prefix[start]) * u128::from(self.powers[end - start]) % m;
        let hash = (u128::from(self.prefix[end]) + m - scaled) % m;
        u64::try_from(hash).ok()
    }
}

/// Returns `hash * base + value` modulo `modulus`.
fn combine(hash: u64, base: u64, value: u64, modulus: u64) -> u64 {
    let product = u128::from(hash) * u128::from(base) + u128::from(value);
    u64::try_from(product % u128::from(modulus)).unwrap_or(0)
}

/// Returns `a * b` modulo `modulus`.
fn mul_mod(a: u64, b: u64, modulus: u64) -> u64 {
    u64::try_from(u128::from(a) * u128::from(b) % u128::from(modulus)).unwrap_or(0)
}
