//! Is power of two.

/// Returns `true` if `x` is a power of two. Zero is not a power of two.
pub fn is_power_of_two(x: u64) -> bool {
    x != 0 && (x & (x - 1)) == 0
}
