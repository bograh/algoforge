//! Miller-Rabin primality test.

const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(m)) as u64
}

fn pow_mod(mut base: u64, mut exp: u64, m: u64) -> u64 {
    let mut result = 1 % m;
    base %= m;
    while exp > 0 {
        if exp & 1 == 1 {
            result = mul_mod(result, base, m);
        }
        base = mul_mod(base, base, m);
        exp >>= 1;
    }
    result
}

/// Checks one base. Requires `n - 1 == d * 2^s` with `d` odd.
fn is_strong_probable_prime(n: u64, a: u64, d: u64, s: u32) -> bool {
    let mut x = pow_mod(a, d, n);
    if x == 1 || x == n - 1 {
        return true;
    }
    for _ in 1..s {
        x = mul_mod(x, x, n);
        if x == n - 1 {
            return true;
        }
    }
    false
}

/// Returns `true` if `n` is prime.
///
/// The test is deterministic for every `u64`: the twelve bases up to 37 are
/// enough to decide primality for all inputs below 2^64.
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for p in BASES {
        if n % p == 0 {
            return n == p;
        }
    }
    let s = (n - 1).trailing_zeros();
    let d = (n - 1) >> s;
    BASES.iter().all(|&a| is_strong_probable_prime(n, a, d, s))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trial_division(n: u64) -> bool {
        n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
    }

    #[test]
    fn small_primes_and_composites() {
        for p in [2, 3, 5, 7, 11, 13, 37, 41] {
            assert!(is_prime(p), "{p} should be prime");
        }
        for c in [0, 1, 4, 9, 15, 21, 25, 27] {
            assert!(!is_prime(c), "{c} should not be prime");
        }
    }

    #[test]
    fn agrees_with_trial_division_below_two_thousand() {
        for n in 0..2000 {
            assert_eq!(is_prime(n), trial_division(n), "mismatch at {n}");
        }
    }

    #[test]
    fn carmichael_numbers_are_rejected() {
        for n in [561, 1105, 1729, 2465] {
            assert!(!is_prime(n));
        }
    }

    #[test]
    fn large_known_primes() {
        assert!(is_prime(1_000_000_007));
        assert!(is_prime((1 << 61) - 1));
    }
}
