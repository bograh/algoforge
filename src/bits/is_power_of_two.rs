//! Is power of two.
//!
//! A positive integer is a power of two exactly when it has a single set bit. In
//! that case `x - 1` flips the set bit off and turns on all the bits below it, so
//! `x & (x - 1)` is zero. Zero must be excluded separately, because `0 - 1`
//! overflows.
//!
//! - Time: O(1)
//! - Space: O(1)
/// Returns `true` if `x` is a power of two. Zero is not a power of two.
///
/// # Examples
///
/// ```
/// use algoforge::bits::is_power_of_two::is_power_of_two;
///
/// assert!(is_power_of_two(64));
/// assert!(!is_power_of_two(96));
/// assert!(!is_power_of_two(0));
/// ```
pub fn is_power_of_two(x: u64) -> bool {
    x != 0 && (x & (x - 1)) == 0
}

/// Returns `true` if `x` is a power of four (1, 4, 16, ...).
///
/// # Examples
///
/// ```
/// use algoforge::bits::is_power_of_two::is_power_of_four;
///
/// assert!(is_power_of_four(16));
/// assert!(!is_power_of_four(8));
/// ```
pub fn is_power_of_four(x: u64) -> bool {
    is_power_of_two(x) && x.trailing_zeros() % 2 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_and_one() {
        assert!(!is_power_of_two(0));
        assert!(is_power_of_two(1));
    }

    #[test]
    fn every_power_of_two_up_to_2_63() {
        for k in 0..64 {
            assert!(is_power_of_two(1u64 << k), "k = {k}");
        }
    }

    #[test]
    fn neighbours_of_powers_are_not_powers() {
        // Start at 4: the neighbours of 2 include 1 = 2^0.
        for k in 2..64 {
            let p = 1u64 << k;
            assert!(!is_power_of_two(p - 1), "p - 1 for k = {k}");
            if p < u64::MAX {
                assert!(!is_power_of_two(p + 1), "p + 1 for k = {k}");
            }
        }
    }

    #[test]
    fn composites_and_odd_numbers() {
        for x in [3u64, 6, 12, 1000, 0x5555_5555_5555_5555] {
            assert!(!is_power_of_two(x), "x = {x}");
        }
    }
    #[test]
    fn power_of_four_exponents_are_even() {
        for k in 0..64 {
            assert_eq!(is_power_of_four(1u64 << k), k % 2 == 0, "k = {k}");
        }
        assert!(!is_power_of_four(0));
        assert!(!is_power_of_four(6));
    }
}
