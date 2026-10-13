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
