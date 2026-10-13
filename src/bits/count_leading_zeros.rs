//! Count leading zeros.

/// Counts the number of zero bits above the most significant set bit of `x`.
///
/// Returns 32 when `x` is zero.
pub fn count_leading_zeros(x: u32) -> u32 {
    let mut count = 0;
    for shift in (0..u32::BITS).rev() {
        if (x >> shift) & 1 != 0 {
            return count;
        }
        count += 1;
    }
    count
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
}
