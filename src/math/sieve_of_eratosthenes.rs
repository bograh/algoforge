//! Sieve of Eratosthenes.

/// Returns every prime `p` with `p <= limit`, in ascending order.
pub fn sieve_of_eratosthenes(limit: usize) -> Vec<usize> {
    if limit < 2 {
        return Vec::new();
    }
    let mut is_prime = vec![true; limit + 1];
    is_prime[0] = false;
    is_prime[1] = false;
    let mut p = 2;
    while p <= limit {
        if is_prime[p] {
            for multiple in (2 * p..=limit).step_by(p) {
                is_prime[multiple] = false;
            }
        }
        p += 1;
    }
    (0..=limit).filter(|&n| is_prime[n]).collect()
}
