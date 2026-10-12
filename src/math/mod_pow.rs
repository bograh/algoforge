//! Modular exponentiation by squaring.
//!
//! Computes `base^exp mod modulus` without ever forming the full power. The
//! exponent is consumed one bit at a time: the running base is squared on every
//! step and multiplied into the result when the current bit is set. All
//! intermediate products are computed in `u128`, so moduli up to `u64::MAX`
//! never overflow.
//!
//! - Time: O(log exp) multiplications
//! - Space: O(1)

/// Returns `base^exp mod modulus`, or `None` when `modulus` is zero.
///
/// `mod_pow(x, 0, 1)` is `0`, since every value is reduced modulo `1`.
///
/// # Examples
///
/// ```
/// use algoforge::math::mod_pow::mod_pow;
///
/// assert_eq!(mod_pow(4, 13, 497), Some(445));
/// assert_eq!(mod_pow(2, 10, 0), None);
/// ```
pub fn mod_pow(base: u64, mut exp: u64, modulus: u64) -> Option<u64> {
    if modulus == 0 {
        return None;
    }
    let m = u128::from(modulus);
    let mut result = 1 % m;
    let mut b = u128::from(base) % m;
    while exp > 0 {
        if exp & 1 == 1 {
            result = result * b % m;
        }
        b = b * b % m;
        exp >>= 1;
    }
    Some(result as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_powers() {
        assert_eq!(mod_pow(2, 10, 1000), Some(24));
        assert_eq!(mod_pow(3, 0, 7), Some(1));
        assert_eq!(mod_pow(0, 5, 7), Some(0));
    }

    #[test]
    fn fermat_little_theorem_holds() {
        let p = 1_000_000_007;
        for a in [2, 3, 5, 123_456_789] {
            assert_eq!(mod_pow(a, p - 1, p), Some(1));
        }
    }

    #[test]
    fn large_modulus_does_not_overflow() {
        // u64::MAX - 1 is congruent to -1, so its square is 1.
        assert_eq!(mod_pow(u64::MAX - 1, 2, u64::MAX), Some(1));
    }

    #[test]
    fn modulus_one_is_always_zero() {
        assert_eq!(mod_pow(7, 0, 1), Some(0));
        assert_eq!(mod_pow(7, 5, 1), Some(0));
    }

    #[test]
    fn zero_modulus_is_rejected() {
        assert_eq!(mod_pow(2, 3, 0), None);
    }
}
