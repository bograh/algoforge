//! Euler's totient function.

/// Returns the number of integers in `1..=n` that are coprime to `n`.
///
/// The totient of `0` is defined here as `0`.
pub fn euler_totient(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut result = n;
    let mut m = n;
    let mut p = 2;
    while p <= m / p {
        if m % p == 0 {
            while m % p == 0 {
                m /= p;
            }
            result -= result / p;
        }
        p += 1;
    }
    if m > 1 {
        result -= result / m;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_values() {
        assert_eq!(euler_totient(1), 1);
        assert_eq!(euler_totient(2), 1);
        assert_eq!(euler_totient(9), 6);
        assert_eq!(euler_totient(36), 12);
    }

    #[test]
    fn zero_is_defined_as_zero() {
        assert_eq!(euler_totient(0), 0);
    }

    #[test]
    fn prime_p_gives_p_minus_one() {
        for p in [3, 5, 7, 97, 1_000_000_007] {
            assert_eq!(euler_totient(p), p - 1);
        }
    }

    #[test]
    fn multiplicative_over_coprime_factors() {
        // phi(9) * phi(25) == phi(225)
        assert_eq!(euler_totient(9) * euler_totient(25), euler_totient(225));
        assert_eq!(euler_totient(225), 120);
    }
}
