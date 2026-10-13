//! Reverse bits.

/// Returns `x` with its 32 bits in reverse order.
pub fn reverse_bits(x: u32) -> u32 {
    let mut value = x;
    let mut reversed = 0;
    for _ in 0..32 {
        reversed = (reversed << 1) | (value & 1);
        value >>= 1;
    }
    reversed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_bit_extremes() {
        assert_eq!(reverse_bits(1), 1 << 31);
        assert_eq!(reverse_bits(1 << 31), 1);
        assert_eq!(reverse_bits(0), 0);
        assert_eq!(reverse_bits(u32::MAX), u32::MAX);
    }

    #[test]
    fn byte_pattern() {
        assert_eq!(reverse_bits(0x0000_00F0), 0x0F00_0000);
        assert_eq!(reverse_bits(0x1234_5678), 0x1E6A_2C48);
    }

    #[test]
    fn reversing_twice_is_identity() {
        let mut seed: u32 = 9;
        for _ in 0..500 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            assert_eq!(reverse_bits(reverse_bits(seed)), seed);
        }
    }
}
