//! 32-bit FNV-1a hash.

const OFFSET_BASIS: u32 = 0x811C_9DC5;
const PRIME: u32 = 0x0100_0193;

/// Computes the 32-bit FNV-1a hash of `data`.
pub fn hash32(data: &[u8]) -> u32 {
    let mut hash = OFFSET_BASIS;
    for &byte in data {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_gives_offset_basis() {
        assert_eq!(hash32(b""), 0x811C_9DC5);
    }

    #[test]
    fn single_byte_vector() {
        assert_eq!(hash32(b"a"), 0xE40C_292C);
    }

    #[test]
    fn word_vector() {
        assert_eq!(hash32(b"foobar"), 0xBF9C_F968);
    }

    #[test]
    fn order_matters() {
        assert_ne!(hash32(b"ab"), hash32(b"ba"));
    }

    #[test]
    fn long_input_wraps_without_panicking() {
        let data = vec![0xABu8; 1 << 16];
        assert_eq!(hash32(&data), hash32(&data.clone()));
    }
}
