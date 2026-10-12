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

/// Returns `phi(i)` for every `i` in `0..=limit`, computed with a sieve.
///
/// Building the whole table costs O(limit log log limit), which is far cheaper
/// than calling [`euler_totient`] once per value.
pub fn totients_up_to(limit: usize) -> Vec<u64> {
    let mut phi: Vec<u64> = (0..=limit as u64).collect();
    let mut i = 2;
    while i <= limit {
        // A value still equal to its index has no smaller prime factor, so i is prime.
        if phi[i] == i as u64 {
            for j in (i..=limit).step_by(i) {
                phi[j] -= phi[j] / i as u64;
            }
        }
        i += 1;
    }
    phi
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

    fn gcd(a: u64, b: u64) -> u64 {
        if b == 0 {
            a
        } else {
            gcd(b, a % b)
        }
    }

    #[test]
    fn table_matches_single_calls() {
        let table = totients_up_to(300);
        for n in 0..=300u64 {
            assert_eq!(table[n as usize], euler_totient(n), "mismatch at {n}");
        }
    }

    #[test]
    fn table_matches_counting_definition() {
        let table = totients_up_to(120);
        for n in 1..=120u64 {
            let count = (1..=n).filter(|&k| gcd(k, n) == 1).count() as u64;
            assert_eq!(table[n as usize], count);
        }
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
