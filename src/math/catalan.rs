//! Catalan numbers.

/// Returns the `n`-th Catalan number, with `C(0) = 1`.
pub fn catalan(n: u64) -> u64 {
    let mut c: u128 = 1;
    for k in 0..n {
        let k = u128::from(k);
        // C(k+1) = C(k) * 2(2k+1) / (k+2); the division is always exact.
        c = c * 2 * (2 * k + 1) / (k + 2);
    }
    c as u64
}
