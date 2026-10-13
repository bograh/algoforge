//! Adler-32 checksum as used by zlib (RFC 1950).

const MOD: u32 = 65521;

/// Computes the Adler-32 checksum of `data`.
pub fn checksum(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + u32::from(byte)) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_wikipedia_example() {
        assert_eq!(checksum(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn empty_input_is_one() {
        assert_eq!(checksum(b""), 1);
    }

    #[test]
    fn single_and_short_inputs() {
        assert_eq!(checksum(b"a"), 0x0062_0062);
        assert_eq!(checksum(b"abc"), 0x024D_0127);
    }

    #[test]
    fn check_string_value() {
        assert_eq!(checksum(b"123456789"), 0x091E_01DE);
    }

    #[test]
    fn changes_when_order_changes() {
        assert_ne!(checksum(b"ab"), checksum(b"ba"));
    }
}
