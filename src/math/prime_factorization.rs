//! Prime factorisation by trial division.
//!
//! Divides out each candidate divisor `d` in increasing order. Each time `d`
//! divides the remaining value, it is recorded together with its multiplicity.
//! Once `d * d` exceeds what is left, the remainder is either 1 or a single
//! prime. Because smaller primes are removed first, every recorded divisor is
//! prime. The factor 2 is handled separately, so the remaining candidates are
//! the odd numbers 3, 5, 7, ...
//!
//! The loop condition `d <= n / d` is `d * d <= n` without the risk of
//! overflow.
//!
//! - Time: O(sqrt(n)) worst case (a prime or a product of two large primes)
//! - Space: O(log n) for the output vector

/// Returns the prime factors of `n` as `(prime, exponent)` pairs in ascending order.
///
/// `0` and `1` have no prime factors and yield an empty vector.
///
/// # Examples
///
/// ```
/// use algoforge::math::prime_factorization::prime_factorization;
///
/// assert_eq!(prime_factorization(360), [(2, 3), (3, 2), (5, 1)]);
/// assert!(prime_factorization(1).is_empty());
/// ```
pub fn prime_factorization(mut n: u64) -> Vec<(u64, u32)> {
    let mut factors = Vec::new();
    if n < 2 {
        return factors;
    }
    // Strip out the factor 2 once, then only try odd candidates.
    let mut d = 2;
    while d <= n / d {
        if n % d == 0 {
            let mut exp = 0;
            while n % d == 0 {
                n /= d;
                exp += 1;
            }
            factors.push((d, exp));
        }
        d = if d == 2 { 3 } else { d + 2 };
    }
    if n > 1 {
        factors.push((n, 1));
    }
    factors
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rebuild(factors: &[(u64, u32)]) -> u64 {
        factors.iter().map(|&(p, e)| p.pow(e)).product()
    }

    #[test]
    fn zero_has_no_factors() {
        assert!(prime_factorization(0).is_empty());
    }

    #[test]
    fn mixed_odd_and_even_factors() {
        assert_eq!(prime_factorization(1701), [(3, 5), (7, 1)]);
        assert_eq!(prime_factorization(2 * 1_000_003), [(2, 1), (1_000_003, 1)]);
    }

    #[test]
    fn tiny_inputs() {
        assert!(prime_factorization(1).is_empty());
        assert_eq!(prime_factorization(2), [(2, 1)]);
        assert_eq!(prime_factorization(97), [(97, 1)]);
    }

    #[test]
    fn composite_with_repeated_factors() {
        assert_eq!(prime_factorization(12), [(2, 2), (3, 1)]);
        assert_eq!(prime_factorization(360), [(2, 3), (3, 2), (5, 1)]);
    }

    #[test]
    fn prime_power() {
        assert_eq!(prime_factorization(1 << 20), [(2, 20)]);
    }

    #[test]
    fn factors_multiply_back_to_input() {
        for n in 2..500 {
            assert_eq!(rebuild(&prime_factorization(n)), n);
        }
    }

    #[test]
    fn product_of_two_primes_near_a_million() {
        assert_eq!(
            prime_factorization(999_985_999_949),
            [(999_983, 1), (1_000_003, 1)]
        );
    }
}
