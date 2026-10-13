//! Trailing zeros of factorials.
//!
//! The number of trailing zeros of `n!` in base `b` is the largest `z` with `b^z`
//! dividing `n!`. For a prime `p`, the exponent of `p` in `n!` is given by
//! Legendre's formula: the sum of `floor(n / p^i)`. For a composite base the
//! answer is limited by the prime that runs out first.
//!
//! - Time: O(log_p n) per prime, plus O(sqrt(b)) trial division for the base
//! - Space: O(log b) for the list of prime factors

/// Returns the exponent of the prime `p` in `n!` (Legendre's formula).
fn legendre(n: u64, p: u64) -> u64 {
    let mut total = 0;
    let mut m = n / p;
    while m > 0 {
        total += m;
        m /= p;
    }
    total
}

/// Splits `base` into prime powers `(p, e)` by trial division.
fn prime_factors(mut base: u64) -> Vec<(u64, u64)> {
    let mut factors = Vec::new();
    let mut exponent = 0;
    while base % 2 == 0 {
        base /= 2;
        exponent += 1;
    }
    if exponent > 0 {
        factors.push((2, exponent));
    }
    // Only odd candidates need checking once 2 is removed.
    let mut p = 3;
    while p <= base / p {
        exponent = 0;
        while base % p == 0 {
            base /= p;
            exponent += 1;
        }
        if exponent > 0 {
            factors.push((p, exponent));
        }
        p += 2;
    }
    if base > 1 {
        factors.push((base, 1));
    }
    factors
}

/// Returns the number of trailing decimal zeros of `n!`.
///
/// # Examples
///
/// ```
/// use algoforge::math::factorial_trailing_zeros::trailing_zeros;
///
/// assert_eq!(trailing_zeros(100), 24);
/// ```
pub fn trailing_zeros(n: u64) -> u64 {
    // Each zero needs a factor 2 and a factor 5, and factors of 5 are the scarcer ones.
    legendre(n, 5)
}

/// Returns the number of trailing zeros of `n!` written in `base`.
///
/// Returns `None` if `base` is less than 2.
///
/// # Examples
///
/// ```
/// use algoforge::math::factorial_trailing_zeros::trailing_zeros_in_base;
///
/// assert_eq!(trailing_zeros_in_base(10, 2), Some(8));
/// ```
pub fn trailing_zeros_in_base(n: u64, base: u64) -> Option<u64> {
    if base < 2 {
        return None;
    }
    // A zero needs e copies of each prime p dividing base, so the answer is the
    // smallest floor(v_p(n!) / e) over those primes.
    prime_factors(base)
        .into_iter()
        .map(|(p, e)| legendre(n, p) / e)
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_factorials() {
        assert_eq!(trailing_zeros(0), 0);
        assert_eq!(trailing_zeros(4), 0);
        assert_eq!(trailing_zeros(5), 1);
        assert_eq!(trailing_zeros(25), 6);
    }

    #[test]
    fn one_hundred_factorial_has_24_zeros() {
        assert_eq!(trailing_zeros(100), 24);
        assert_eq!(trailing_zeros_in_base(100, 10), Some(24));
    }

    #[test]
    fn base_two_and_base_twelve() {
        // 10! = 3628800 = 2^8 * 3^4 * 5^2 * 7
        assert_eq!(trailing_zeros_in_base(10, 2), Some(8));
        assert_eq!(trailing_zeros_in_base(10, 12), Some(4));
    }

    #[test]
    fn large_power_of_two_base() {
        // v_2(100!) = 97, and 97 / 20 = 4.
        assert_eq!(trailing_zeros_in_base(100, 1 << 20), Some(4));
    }

    #[test]
    fn invalid_bases_are_rejected() {
        assert_eq!(trailing_zeros_in_base(10, 0), None);
        assert_eq!(trailing_zeros_in_base(10, 1), None);
    }
}
