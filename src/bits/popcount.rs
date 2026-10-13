//! Population count.

/// Returns the number of set bits in `x`.
pub fn popcount(mut x: u64) -> u32 {
    let mut count = 0;
    while x != 0 {
        // Clearing the lowest set bit removes exactly one bit per iteration.
        x &= x - 1;
        count += 1;
    }
    count
}
