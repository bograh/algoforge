//! Population count.
//!
//! The population count (Hamming weight) of a word is the number of bits set to 1.
//! It underlies many bit tricks, such as Hamming distance and subset sizes.
//!
//! Kernighan's loop does one iteration per set bit. The SWAR version uses a fixed
//! sequence of masks, shifts and one multiplication.
//!
//! - Time: O(1) for the SWAR form, O(number of set bits) for Kernighan's loop
//! - Space: O(1)
/// Returns the number of set bits in `x`.
///
/// Uses SWAR (SIMD within a register): adjacent bit pairs, then nibbles, are summed
/// in parallel. A multiplication by `0x0101...` adds all the byte counts into the
/// top byte.
///
/// # Examples
///
/// ```
/// use algoforge::bits::popcount::popcount;
///
/// assert_eq!(popcount(0b1011_0000), 3);
/// assert_eq!(popcount(u64::MAX), 64);
/// ```
pub fn popcount(x: u64) -> u32 {
    let x = x - ((x >> 1) & 0x5555_5555_5555_5555);
    let x = (x & 0x3333_3333_3333_3333) + ((x >> 2) & 0x3333_3333_3333_3333);
    let x = (x + (x >> 4)) & 0x0f0f_0f0f_0f0f_0f0f;
    (x.wrapping_mul(0x0101_0101_0101_0101) >> 56) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_known_values() {
        assert_eq!(popcount(0), 0);
        assert_eq!(popcount(1), 1);
        assert_eq!(popcount(0b1011), 3);
        assert_eq!(popcount(u64::MAX), 64);
        assert_eq!(popcount(1 << 63), 1);
    }

    #[test]
    fn single_bits_each_count_one() {
        for i in 0..64 {
            assert_eq!(popcount(1u64 << i), 1, "bit {i}");
        }
    }

    #[test]
    fn clearing_lowest_bit_reduces_count_by_one() {
        let x = 0b1011_0100u64;
        assert_eq!(popcount(x & (x - 1)), popcount(x) - 1);
    }

    #[test]
    fn matches_std_count_ones_on_pseudo_random_values() {
        let mut seed: u64 = 3;
        for _ in 0..1000 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            assert_eq!(popcount(seed), seed.count_ones());
        }
    }
    #[test]
    fn alternating_patterns() {
        assert_eq!(popcount(0x5555_5555_5555_5555), 32);
        assert_eq!(popcount(0xAAAA_AAAA_AAAA_AAAA), 32);
        assert_eq!(popcount(0x0F0F_0F0F_0F0F_0F0F), 32);
        assert_eq!(popcount(0x8000_0000_0000_0001), 2);
    }
}
