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
