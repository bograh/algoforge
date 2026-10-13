//! Polynomial rolling hash with O(1) substring hashes.
//!
//! A string `s` of length `n` hashes to `sum (s[i] + 1) * base^(n - 1 - i)`
//! modulo a prime-like `modulus`. Prefix hashes are stored once, so the hash of
//! any substring `s[l..r]` is `prefix[r] - prefix[l] * base^(r - l)` in O(1).
//! Products go through `u128`, so moduli up to `u64::MAX` are safe. Hash
//! equality is probabilistic: unequal strings can collide, so use it as a fast
//! filter and confirm matches when correctness matters.
//!
//! - Preprocessing: O(n) time and space
//! - Each substring hash query: O(1) time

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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::strings::polynomial_hash::PolynomialHash;
    ///
    /// let h = PolynomialHash::new(b"banana", 131, 1_000_000_007).unwrap();
    /// assert_eq!(h.substrings_equal((1, 3), (3, 5)), Some(true));
    /// ```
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

    /// Returns `Some(true)` if the two ranges have equal hashes, or `None` if
    /// either range is invalid.
    ///
    /// Hashes can collide, so `true` is strong evidence of equality, not proof.
    pub fn substrings_equal(&self, a: (usize, usize), b: (usize, usize)) -> Option<bool> {
        Some(self.substring_hash(a.0, a.1)? == self.substring_hash(b.0, b.1)?)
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

#[cfg(test)]
mod tests {
    use super::*;

    const MOD: u64 = 1_000_000_007;

    #[test]
    fn single_byte_hash_is_byte_plus_one() {
        let h = PolynomialHash::new(b"a", 31, MOD).unwrap();
        assert_eq!(h.substring_hash(0, 1), Some(98));
    }

    #[test]
    fn two_byte_hash_follows_horner_rule() {
        // ('a' + 1) * 31 + ('b' + 1) = 98 * 31 + 99
        let h = PolynomialHash::new(b"ab", 31, MOD).unwrap();
        assert_eq!(h.substring_hash(0, 2), Some(3137));
    }

    #[test]
    fn repeated_substrings_hash_equal() {
        let h = PolynomialHash::new(b"abcabc", 131, MOD).unwrap();
        assert_eq!(h.substring_hash(0, 3), h.substring_hash(3, 6));
    }

    #[test]
    fn different_substrings_hash_differently() {
        let h = PolynomialHash::new(b"abc", 131, MOD).unwrap();
        assert_ne!(h.substring_hash(0, 1), h.substring_hash(1, 2));
    }

    #[test]
    fn empty_substring_hashes_to_zero() {
        let h = PolynomialHash::new(b"abc", 131, MOD).unwrap();
        assert_eq!(h.substring_hash(2, 2), Some(0));
    }

    #[test]
    fn invalid_ranges_return_none() {
        let h = PolynomialHash::new(b"abc", 131, MOD).unwrap();
        assert_eq!(h.substring_hash(2, 1), None);
        assert_eq!(h.substring_hash(0, 4), None);
    }

    #[test]
    fn invalid_parameters_return_none() {
        assert!(PolynomialHash::new(b"x", 31, 1).is_none());
        assert!(PolynomialHash::new(b"x", 31, 10).is_none());
    }

    #[test]
    fn substrings_equal_compares_ranges() {
        let h = PolynomialHash::new(b"abcabc", 131, MOD).unwrap();
        assert_eq!(h.substrings_equal((0, 3), (3, 6)), Some(true));
        assert_eq!(h.substrings_equal((0, 2), (1, 3)), Some(false));
        assert_eq!(h.substrings_equal((0, 2), (5, 9)), None);
    }

    #[test]
    fn large_prime_modulus_does_not_overflow() {
        let m = (1u64 << 61) - 1;
        let h = PolynomialHash::new(b"abcabc", 911_382_323, m).unwrap();
        assert_eq!(h.substrings_equal((0, 3), (3, 6)), Some(true));
        assert_eq!(h.substrings_equal((0, 2), (1, 3)), Some(false));
    }
}
