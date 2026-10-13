//! DJB2 string hash by Daniel J. Bernstein.

const SEED: u32 = 5381;

/// Computes the DJB2 hash of `data`, starting from 5381.
pub fn hash(data: &[u8]) -> u32 {
    data.iter().fold(SEED, |h, &byte| {
        h.wrapping_mul(33).wrapping_add(u32::from(byte))
    })
}

/// DJB2a: the same seed and multiplier, but XORs each byte in instead of adding it.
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
