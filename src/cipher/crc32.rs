//! CRC-32 checksum (IEEE 802.3, reflected polynomial 0xEDB88320).

/// Reflected form of the IEEE 802.3 polynomial.
const POLY: u32 = 0xEDB8_8320;

/// Lookup table: the CRC of each possible byte, built at compile time.
const TABLE: [u32; 256] = build_table();

const fn build_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 != 0 {
                POLY ^ (crc >> 1)
            } else {
                crc >> 1
            };
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}

/// Computes the CRC-32 of `data`.
pub fn checksum(data: &[u8]) -> u32 {
    let mut hasher = Crc32::new();
    hasher.update(data);
    hasher.finish()
}

/// Incremental CRC-32 state, for data that arrives in pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crc32 {
    state: u32,
}

impl Crc32 {
    /// Starts a new checksum, equal to the checksum of empty input.
    pub fn new() -> Self {
        Crc32 { state: !0 }
    }

    /// Adds `data` to the checksum.
    pub fn update(&mut self, data: &[u8]) {
        for &byte in data {
            let index = ((self.state ^ u32::from(byte)) & 0xff) as usize;
            self.state = TABLE[index] ^ (self.state >> 8);
        }
    }

    /// Returns the checksum of everything added so far.
    pub fn finish(&self) -> u32 {
        !self.state
    }
}

impl Default for Crc32 {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bit-at-a-time reference, kept to check the table against.
    fn bitwise(data: &[u8]) -> u32 {
        let mut crc = !0u32;
        for &byte in data {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (POLY & mask);
            }
        }
        !crc
    }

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

    #[test]
    fn table_matches_bitwise_reference() {
        let data: Vec<u8> = (0..=255u8).cycle().take(10_240).collect();
        assert_eq!(checksum(&data), bitwise(&data));
    }

    #[test]
    fn byte_by_byte_streaming_matches_one_shot() {
        let data = b"streaming in single bytes";
        let mut hasher = Crc32::default();
        for byte in data {
            hasher.update(std::slice::from_ref(byte));
        }
        assert_eq!(hasher.finish(), checksum(data));
    }
}
