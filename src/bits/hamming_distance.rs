//! Hamming distance.

/// Counts the number of bit positions at which two `u64` values differ.
pub fn hamming_distance(a: u64, b: u64) -> u32 {
    let mut diff = a ^ b;
    let mut count = 0;
    while diff != 0 {
        diff &= diff - 1;
        count += 1;
    }
    count
}
