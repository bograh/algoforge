//! Pollard's rho factorisation.
//!
//! Finds a nontrivial divisor of a composite number by iterating the map
//! `x -> x^2 + c (mod n)`. Modulo any prime factor `p` of `n` the sequence
//! eventually cycles, after about `sqrt(p)` steps, which is much sooner than
//! the cycle modulo `n`. Floyd's method compares `x` with `y`, which runs twice
//! as fast, and `gcd(|x - y|, n)` exposes the factor once the two agree modulo
//! `p` but not modulo `n`.
//!
//! When the gcd comes out as `n` itself, the attempt is retried with another
//! constant `c`. Even numbers are handled up front.
//!
//! - Time: O(n^(1/4)) expected steps for the smallest prime factor `p` (about
//!   `sqrt(p)` iterations)
//! - Space: O(1)

/// Upper bound on the Floyd iterations for one polynomial constant.
const MAX_STEPS: u64 = 1 << 18;
/// Number of polynomial constants tried before giving up.
const ATTEMPTS: u64 = 8;

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// One bounded run of Floyd's cycle detection on `x -> x^2 + c (mod n)`.
fn rho_attempt(n: u64, c: u64) -> Option<u64> {
    let step = |x: u64| ((u128::from(x) * u128::from(x) + u128::from(c)) % u128::from(n)) as u64;
    let (mut x, mut y, mut d) = (2u64, 2u64, 1u64);
    let mut steps = 0;
    while d == 1 && steps < MAX_STEPS {
        x = step(x);
        y = step(step(y));
        d = gcd(x.abs_diff(y), n);
        steps += 1;
    }
    (d != 1 && d != n).then_some(d)
}

/// Returns a nontrivial factor of `n`, or `None` if none was found.
///
/// Returns `None` for `n < 4`. Prime inputs yield `None` after a bounded
/// amount of work, so the function is safe to call on any `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::math::pollard_rho::pollard_rho;
///
/// let d = pollard_rho(8051).unwrap();
/// assert!(d == 83 || d == 97);
/// assert_eq!(pollard_rho(1_000_000_007), None);
/// ```
pub fn pollard_rho(n: u64) -> Option<u64> {
    if n < 4 {
        return None;
    }
    if n % 2 == 0 {
        return Some(2);
    }
    // A cycle that lands on n (rather than a proper divisor) is retried with a new constant.
    (1..=ATTEMPTS).find_map(|c| rho_attempt(n, c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_nontrivial_factor(n: u64) {
        let d = pollard_rho(n).expect("composite input should yield a factor");
        assert!(d > 1 && d < n, "factor {d} of {n} is trivial");
        assert_eq!(n % d, 0, "{d} does not divide {n}");
    }

    #[test]
    fn small_inputs_have_no_factor() {
        assert_eq!(pollard_rho(0), None);
        assert_eq!(pollard_rho(3), None);
    }

    #[test]
    fn even_numbers_return_two() {
        assert_eq!(pollard_rho(100), Some(2));
    }

    #[test]
    fn prime_inputs_give_up() {
        assert_eq!(pollard_rho(1_000_000_007), None);
        assert_eq!(pollard_rho(2_147_483_647), None);
    }

    #[test]
    fn splits_small_semiprimes() {
        assert_nontrivial_factor(8051); // 83 * 97
        assert_nontrivial_factor(10403); // 101 * 103
    }

    #[test]
    fn splits_a_product_of_two_primes_near_a_million() {
        assert_nontrivial_factor(999_985_999_949); // 999983 * 1000003
    }
}
