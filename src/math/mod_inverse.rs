//! Modular multiplicative inverse.
//!
//! `a` has an inverse modulo `m` exactly when `gcd(a, m) == 1`. The inverse is
//! found with the extended Euclidean algorithm: running it on `(a, m)` yields a
//! Bezout coefficient `s` with `a * s + m * t = 1`, and `s mod m` is the
//! inverse. Only the coefficient of `a` is tracked, which is all that is needed.
//!
//! - Time: O(log m)
//! - Space: O(1)

/// Returns `x` in `[0, m)` with `a * x % m == 1`, or `None` if no inverse exists.
///
/// Returns `None` when `m` is zero. Inputs `a >= m` are reduced first.
///
/// # Examples
///
/// ```
/// use algoforge::math::mod_inverse::mod_inverse;
///
/// assert_eq!(mod_inverse(3, 7), Some(5));
/// assert_eq!(mod_inverse(6, 9), None);
/// ```
pub fn mod_inverse(a: u64, m: u64) -> Option<u64> {
    if m == 0 {
        return None;
    }
    // Reducing first keeps the Euclidean remainders small; it does not change the answer.
    let (mut old_r, mut r) = (i128::from(a % m), i128::from(m));
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
    }
    if old_r != 1 {
        return None;
    }
    Some(old_s.rem_euclid(i128::from(m)) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_inverses() {
        assert_eq!(mod_inverse(3, 7), Some(5));
        assert_eq!(mod_inverse(10, 17), Some(12));
        assert_eq!(mod_inverse(1, 2), Some(1));
    }

    #[test]
    fn no_inverse_when_not_coprime() {
        assert_eq!(mod_inverse(6, 9), None);
        assert_eq!(mod_inverse(0, 5), None);
    }

    #[test]
    fn product_with_inverse_is_one() {
        let m = 1_000_000_007u64;
        for a in [2u64, 123_456, m - 1] {
            let inv = mod_inverse(a, m).unwrap();
            assert_eq!(u128::from(a) * u128::from(inv) % u128::from(m), 1);
        }
    }

    #[test]
    fn unreduced_input_gives_same_inverse() {
        assert_eq!(mod_inverse(3 + 7 * 100, 7), mod_inverse(3, 7));
        assert!(mod_inverse(u64::MAX, 1_000_000_007).is_some());
        assert_eq!(
            mod_inverse(u64::MAX, 1_000_000_007),
            mod_inverse(u64::MAX % 1_000_000_007, 1_000_000_007)
        );
    }

    #[test]
    fn modulus_edge_cases() {
        assert_eq!(mod_inverse(5, 0), None);
        assert_eq!(mod_inverse(5, 1), Some(0));
    }
}
