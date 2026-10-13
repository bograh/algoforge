//! Next power of two.

/// Returns the smallest power of two that is at least `x`, or `None` if it would
/// not fit in a `u64`.
pub fn next_power_of_two(x: u64) -> Option<u64> {
    if x <= 1 {
        return Some(1);
    }
    // Bit length of x - 1 is 64 - leading_zeros; shifting 1 by it gives the answer.
    1u64.checked_shl(64 - (x - 1).leading_zeros())
}
