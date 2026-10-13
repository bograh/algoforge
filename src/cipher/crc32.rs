//! CRC-32 checksum (IEEE 802.3, reflected polynomial 0xEDB88320).

/// Reflected form of the IEEE 802.3 polynomial.
const POLY: u32 = 0xEDB8_8320;

/// Computes the CRC-32 of `data`.
pub fn checksum(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            // Shift out the low bit, and XOR in the polynomial when it was set.
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (POLY & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_check_value() {
        assert_eq!(checksum(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn empty_input_is_zero() {
        assert_eq!(checksum(b""), 0);
    }

    #[test]
    fn single_byte() {
        assert_eq!(checksum(b"a"), 0xE8B7_BE43);
    }

    #[test]
    fn pangram() {
        assert_eq!(
            checksum(b"The quick brown fox jumps over the lazy dog"),
            0x414F_A339
        );
    }

    #[test]
    fn detects_a_single_flipped_bit() {
        let mut data = b"checksummed payload".to_vec();
        let original = checksum(&data);
        data[5] ^= 0x01;
        assert_ne!(checksum(&data), original);
    }
}
