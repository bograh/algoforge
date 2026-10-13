//! Pollard's rho factorisation.

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// One run of Floyd's cycle detection on `x -> x^2 + c (mod n)`.
fn rho_attempt(n: u64, c: u64) -> Option<u64> {
    let step = |x: u64| ((u128::from(x) * u128::from(x) + u128::from(c)) % u128::from(n)) as u64;
    let (mut x, mut y, mut d) = (2u64, 2u64, 1u64);
    while d == 1 {
        x = step(x);
        y = step(step(y));
        d = gcd(x.abs_diff(y), n);
    }
    (d != n).then_some(d)
}

/// Returns a nontrivial factor of `n`, or `None` if none was found.
///
/// `n` should be composite: for a prime the search never finds a factor.
pub fn pollard_rho(n: u64) -> Option<u64> {
    if n < 4 {
        return None;
    }
    if n % 2 == 0 {
        return Some(2);
    }
    rho_attempt(n, 1)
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
    fn splits_small_semiprimes() {
        assert_nontrivial_factor(8051); // 83 * 97
        assert_nontrivial_factor(10403); // 101 * 103
    }

    #[test]
    fn splits_a_product_of_two_primes_near_a_million() {
        assert_nontrivial_factor(999_985_999_949); // 999983 * 1000003
    }
}
