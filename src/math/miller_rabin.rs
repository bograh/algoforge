//! Miller-Rabin primality test.
//!
//! Writes `n - 1 = d * 2^s` with `d` odd, then checks that a base `a` either
//! gives `a^d == 1` or reaches `-1` after at most `s - 1` squarings. A prime
//! passes for every base. A composite passes only for a minority of bases,
//! the "strong liars". The twelve bases from 2 to 37 are known to contain no
//! liar for any `n` below 2^64, so the test is deterministic over `u64`.
//!
//! Each modular product goes through `u128`, so no intermediate value overflows.
//!
//! - Time: O(k log^2 n) for k bases, here k <= 12 (per base: O(log n) squarings)
//! - Space: O(1)

const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
/// Below this bound, the first four bases alone decide primality.
const SMALL_BOUND: u64 = 3_215_031_751;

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
///
/// # Examples
///
/// ```
/// use algoforge::math::miller_rabin::is_prime;
///
/// assert!(is_prime(1_000_000_007));
/// assert!(!is_prime(561)); // a Carmichael number
/// ```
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
    // Bases 2, 3, 5 and 7 are a complete witness set below SMALL_BOUND.
    let bases = if n < SMALL_BOUND {
        &BASES[..4]
    } else {
        &BASES[..]
    };
    bases.iter().all(|&a| is_strong_probable_prime(n, a, d, s))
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
    fn strong_pseudoprime_to_first_four_bases_is_rejected() {
        // 151 * 751 * 28351: passes the test with bases 2, 3, 5 and 7.
        assert!(!is_prime(3_215_031_751));
    }

    #[test]
    fn largest_u64_prime() {
        assert!(is_prime(u64::MAX - 58));
        assert!(!is_prime(u64::MAX));
    }

    #[test]
    fn large_known_primes() {
        assert!(is_prime(1_000_000_007));
        assert!(is_prime((1 << 61) - 1));
    }
}
