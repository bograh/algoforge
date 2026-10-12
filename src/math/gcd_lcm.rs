//! Greatest common divisor and least common multiple.
//!
//! [`gcd`] uses the Euclidean algorithm: `gcd(a, b) = gcd(b, a mod b)` until the
//! remainder is zero. [`lcm`] is derived from the identity
//! `lcm(a, b) * gcd(a, b) = a * b`, dividing first to keep intermediate values
//! small.
//!
//! - Time: O(log min(a, b)) for [`gcd`], one gcd call plus one multiplication
//!   for [`lcm`]
//! - Space: O(1)

/// Returns the greatest common divisor of `a` and `b`.
///
/// `gcd(0, 0)` is defined as `0`.
///
/// # Examples
///
/// ```
/// use algoforge::math::gcd_lcm::gcd;
///
/// assert_eq!(gcd(84, 36), 12);
/// assert_eq!(gcd(0, 7), 7);
/// ```
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Returns the least common multiple of `a` and `b`, or `None` if the result
/// does not fit in a `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::math::gcd_lcm::lcm;
///
/// assert_eq!(lcm(4, 6), Some(12));
/// assert_eq!(lcm(u64::MAX, 2), None);
/// ```
pub fn lcm(a: u64, b: u64) -> Option<u64> {
    if a == 0 || b == 0 {
        return Some(0);
    }
    (a / gcd(a, b)).checked_mul(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gcd_of_small_values() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(17, 5), 1);
        assert_eq!(gcd(42, 42), 42);
    }

    #[test]
    fn gcd_with_zero() {
        assert_eq!(gcd(0, 9), 9);
        assert_eq!(gcd(9, 0), 9);
        assert_eq!(gcd(0, 0), 0);
    }

    #[test]
    fn lcm_of_small_values() {
        assert_eq!(lcm(4, 6), Some(12));
        assert_eq!(lcm(7, 13), Some(91));
        assert_eq!(lcm(21, 6), Some(42));
    }

    #[test]
    fn lcm_with_zero() {
        assert_eq!(lcm(0, 5), Some(0));
        assert_eq!(lcm(5, 0), Some(0));
    }

    #[test]
    fn lcm_overflow_returns_none() {
        assert_eq!(lcm(u64::MAX, 2), None);
        assert_eq!(lcm(u64::MAX, u64::MAX), Some(u64::MAX));
    }

    #[test]
    fn gcd_times_lcm_equals_product() {
        for (a, b) in [(48u64, 180u64), (99, 1001), (1, 1)] {
            assert_eq!(gcd(a, b) * lcm(a, b).unwrap(), a * b);
        }
    }
}
