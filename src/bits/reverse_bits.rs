//! Reverse bits.
//!
//! Bit reversal appears in FFT index permutations and some hashing and coding
//! schemes. A naive loop moves one bit per iteration. The mask-and-swap method
//! exchanges bits in parallel: each stage swaps the two halves of every group, so
//! five stages reverse 32 bits.
//!
//! - Time: O(log w) for a w-bit word (5 stages), O(w) for the loop
//! - Space: O(1)
/// Returns `x` with its 32 bits in reverse order.
///
/// # Examples
///
/// ```
/// use algoforge::bits::reverse_bits::reverse_bits;
///
/// assert_eq!(reverse_bits(1), 0x8000_0000);
/// assert_eq!(reverse_bits(reverse_bits(42)), 42);
/// ```
pub fn reverse_bits(x: u32) -> u32 {
    let x = ((x >> 1) & 0x5555_5555) | ((x & 0x5555_5555) << 1);
    let x = ((x >> 2) & 0x3333_3333) | ((x & 0x3333_3333) << 2);
    let x = ((x >> 4) & 0x0F0F_0F0F) | ((x & 0x0F0F_0F0F) << 4);
    let x = ((x >> 8) & 0x00FF_00FF) | ((x & 0x00FF_00FF) << 8);
    x.rotate_left(16)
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
    #[test]
    fn reverse_of_one_hot_positions_matches_loop_definition() {
        for i in 0..32 {
            assert_eq!(reverse_bits(1 << i), 1 << (31 - i));
        }
    }
}
