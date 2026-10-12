//! Sieve of Eratosthenes.
//!
//! Lists all primes up to a limit by crossing out composites. A table of
//! `limit + 1` flags starts with every entry set to prime. For each `p` still
//! marked prime, the multiples of `p` are cleared, starting at `p * p`: any
//! smaller multiple `k * p` with `k < p` has a prime factor below `p` and was
//! already cleared. Once `p * p` exceeds the limit, the remaining flags are the
//! primes.
//!
//! - Time: O(n log log n)
//! - Space: O(n) flags, plus the output vector

/// Returns every prime `p` with `p <= limit`, in ascending order.
///
/// # Examples
///
/// ```
/// use algoforge::math::sieve_of_eratosthenes::sieve_of_eratosthenes;
///
/// assert_eq!(sieve_of_eratosthenes(20), [2, 3, 5, 7, 11, 13, 17, 19]);
/// assert_eq!(sieve_of_eratosthenes(100).len(), 25);
/// ```
pub fn sieve_of_eratosthenes(limit: usize) -> Vec<usize> {
    if limit < 2 {
        return Vec::new();
    }
    let mut is_prime = vec![true; limit + 1];
    is_prime[0] = false;
    is_prime[1] = false;
    let mut p = 2;
    // `p <= limit / p` is `p * p <= limit` without the risk of overflow.
    while p <= limit / p {
        if is_prime[p] {
            for multiple in (p * p..=limit).step_by(p) {
                is_prime[multiple] = false;
            }
        }
        p += 1;
    }
    (0..=limit).filter(|&n| is_prime[n]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_limits() {
        assert_eq!(sieve_of_eratosthenes(0), Vec::<usize>::new());
        assert_eq!(sieve_of_eratosthenes(1), Vec::<usize>::new());
        assert_eq!(sieve_of_eratosthenes(2), [2]);
        assert_eq!(sieve_of_eratosthenes(10), [2, 3, 5, 7]);
    }

    #[test]
    fn first_primes_under_fifty() {
        assert_eq!(
            sieve_of_eratosthenes(50),
            [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47]
        );
    }

    #[test]
    fn prime_count_below_one_thousand() {
        assert_eq!(sieve_of_eratosthenes(1000).len(), 168);
    }

    #[test]
    fn matches_trial_division_on_larger_range() {
        let by_trial: Vec<usize> = (2..=2000)
            .filter(|&n| (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0))
            .collect();
        assert_eq!(sieve_of_eratosthenes(2000), by_trial);
    }

    #[test]
    fn square_boundary_is_handled() {
        assert_eq!(sieve_of_eratosthenes(4), [2, 3]);
        assert_eq!(sieve_of_eratosthenes(9), [2, 3, 5, 7]);
        assert_eq!(sieve_of_eratosthenes(49).last(), Some(&47));
    }

    #[test]
    fn every_result_has_no_divisor() {
        for p in sieve_of_eratosthenes(500) {
            assert!((2..p).all(|d| p % d != 0), "{p} is not prime");
        }
    }
}
