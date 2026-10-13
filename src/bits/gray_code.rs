//! Gray code.

/// Returns the Gray code of `n`.
pub fn gray_encode(n: u64) -> u64 {
    n ^ (n >> 1)
}

/// Returns the value whose Gray code is `g`.
pub fn gray_decode(g: u64) -> u64 {
    // Each step folds in the bits shifted down by the step size.
    let mut n = g;
    let mut shift = 1;
    while shift < 64 {
        n ^= n >> shift;
        shift <<= 1;
    }
    n
}
