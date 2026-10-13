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
