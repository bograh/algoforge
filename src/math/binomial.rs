//! Binomial coefficients.

/// Returns `n choose k`, or `0` when `k > n`.
pub fn binomial(n: u64, k: u64) -> u64 {
    if k > n {
        return 0;
    }
    let k = k.min(n - k);
    let mut result: u128 = 1;
    for i in 1..=k {
        // After step i, result equals n-k+i choose i, so the division is exact.
        result = result * u128::from(n - k + i) / u128::from(i);
    }
    result as u64
}
