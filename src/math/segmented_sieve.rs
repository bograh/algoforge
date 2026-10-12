//! Segmented sieve of Eratosthenes.

/// Integer square root: the largest `r` with `r * r <= n`.
fn isqrt(n: u64) -> u64 {
    let mut r = (n as f64).sqrt() as u64;
    while u128::from(r) * u128::from(r) > u128::from(n) {
        r -= 1;
    }
    while u128::from(r + 1) * u128::from(r + 1) <= u128::from(n) {
        r += 1;
    }
    r
}

/// Returns every prime `p` with `low <= p <= high`, in ascending order.
pub fn segmented_sieve(low: u64, high: u64) -> Vec<u64> {
    if high < low {
        return Vec::new();
    }
    let width = (high - low) as usize + 1;
    let mut is_prime = vec![true; width];

    // Every composite in the segment has a prime factor no larger than sqrt(high).
    let root = isqrt(high);
    let base_primes = (2..=root).filter(|&n| (2..).take_while(|d| d * d <= n).all(|d| n % d != 0));
    for p in base_primes {
        let first_multiple = u128::from(low).div_ceil(u128::from(p)) * u128::from(p);
        let start = first_multiple.max(u128::from(p) * u128::from(p));
        let mut m = start;
        while m <= u128::from(high) {
            is_prime[(m - u128::from(low)) as usize] = false;
            m += u128::from(p);
        }
    }
    (0..width)
        .filter(|&i| is_prime[i])
        .map(|i| low + i as u64)
        .collect()
}
