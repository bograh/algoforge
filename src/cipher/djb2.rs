//! DJB2 string hash by Daniel J. Bernstein.
//!
//! DJB2 is a simple multiplicative string hash, popular for its speed and
//! small code. It starts from the seed 5381, and for each byte computes
//! `hash * 33 + byte`. The multiplier can be written as a shift and an add
//! (`hash << 5` plus `hash`), which is why it was cheap on early hardware. The
//! result wraps modulo 2^32.
//!
//! [`hash_xor`] is the DJB2a variant. It XORs the byte in after multiplying,
//! which mixes the low bits a little more evenly. Both variants treat the
//! input as bytes, so non-ASCII text hashes by its encoding.
//!
//! DJB2 is not collision resistant and is cheap to attack, so it fits
//! internal hash tables and string interning but not any table keyed by
//! untrusted input.
//!
//! - Time: O(n) for n bytes
//! - Space: O(1)

const SEED: u32 = 5381;

/// Computes the DJB2 hash of `data`, starting from 5381.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::djb2::hash;
///
/// assert_eq!(hash(b"a"), 177_670);
/// ```
pub fn hash(data: &[u8]) -> u32 {
    data.iter().fold(SEED, |h, &byte| {
        h.wrapping_mul(33).wrapping_add(u32::from(byte))
    })
}

/// DJB2a: the same seed and multiplier, but XORs each byte in instead of adding it.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::djb2::hash_xor;
///
/// assert_eq!(hash_xor(b""), 5381);
/// ```
pub fn hash_xor(data: &[u8]) -> u32 {
    data.iter()
        .fold(SEED, |h, &byte| h.wrapping_mul(33) ^ u32::from(byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_is_the_seed() {
        assert_eq!(hash(b""), 5381);
    }

    #[test]
    fn single_byte() {
        assert_eq!(hash(b"a"), 177_670);
    }

    #[test]
    fn short_word() {
        assert_eq!(hash(b"foobar"), 4_259_602_622);
    }

    #[test]
    fn order_matters() {
        assert_ne!(hash(b"listen"), hash(b"silent"));
    }

    #[test]
    fn long_input_wraps() {
        let data = vec![b'z'; 10_000];
        let mut expected: u32 = 5381;
        for _ in 0..data.len() {
            expected = expected.wrapping_mul(33).wrapping_add(u32::from(b'z'));
        }
        assert_eq!(hash(&data), expected);
    }

    #[test]
    fn xor_variant_differs_and_matches_its_definition() {
        assert_eq!(hash_xor(b"a"), 5381u32.wrapping_mul(33) ^ 97);
        assert_ne!(hash_xor(b"abc"), hash(b"abc"));
        assert_eq!(hash_xor(b""), hash(b""));
    }
}
