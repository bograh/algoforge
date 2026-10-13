//! Count leading zeros.

/// Counts the number of zero bits above the most significant set bit of `x`.
///
/// Returns 32 when `x` is zero.
pub fn count_leading_zeros(x: u32) -> u32 {
    if x == 0 {
        return 32;
    }
    let mut n = 0;
    let mut value = x;
    for half in [16u32, 8, 4, 2, 1] {
        if (value >> (32 - half)) == 0 {
            n += half;
            value <<= half;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_has_all_bits_clear() {
        assert_eq!(count_leading_zeros(0), 32);
    }

    #[test]
    fn single_bit_positions() {
        assert_eq!(count_leading_zeros(1), 31);
        assert_eq!(count_leading_zeros(0x8000_0000), 0);
        assert_eq!(count_leading_zeros(1 << 16), 15);
    }

    #[test]
    fn mixed_values() {
        assert_eq!(count_leading_zeros(0xFF), 24);
        assert_eq!(count_leading_zeros(u32::MAX), 0);
        assert_eq!(count_leading_zeros(0x0012_3456), 11);
    }

    #[test]
    fn matches_bit_position_for_powers_of_two() {
        for k in 0u32..32 {
            assert_eq!(count_leading_zeros(1 << k), 31 - k);
        }
    }

    #[test]
    fn all_ones_prefixes() {
        for k in 1u32..=32 {
            let x = u32::MAX >> (32 - k);
            assert_eq!(count_leading_zeros(x), 32 - k);
        }
    }
}
