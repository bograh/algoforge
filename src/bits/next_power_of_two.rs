//! Next power of two.
//!
//! Rounds a value up to the nearest power of two. The bit length of `x - 1` gives
//! the exponent directly, because the answer is `2^(bit length of x - 1)`. The
//! leading-zero count is a single instruction on most CPUs.
//!
//! - Time: O(1)
//! - Space: O(1)
/// Returns the smallest power of two that is at least `x`, or `None` if it would
/// not fit in a `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::bits::next_power_of_two::next_power_of_two;
///
/// assert_eq!(next_power_of_two(17), Some(32));
/// assert_eq!(next_power_of_two(64), Some(64));
/// assert_eq!(next_power_of_two(u64::MAX), None);
/// ```
pub fn next_power_of_two(x: u64) -> Option<u64> {
    if x <= 1 {
        return Some(1);
    }
    // Bit length of x - 1 is 64 - leading_zeros; shifting 1 by it gives the answer.
    1u64.checked_shl(64 - (x - 1).leading_zeros())
}

/// Returns the largest power of two that is at most `x`, or `None` for zero.
///
/// # Examples
///
/// ```
/// use algoforge::bits::next_power_of_two::previous_power_of_two;
///
/// assert_eq!(previous_power_of_two(17), Some(16));
/// ```
pub fn previous_power_of_two(x: u64) -> Option<u64> {
    if x == 0 {
        return None;
    }
    Some(1 << (63 - x.leading_zeros()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_and_one_map_to_one() {
        assert_eq!(next_power_of_two(0), Some(1));
        assert_eq!(next_power_of_two(1), Some(1));
    }

    #[test]
    fn exact_powers_are_unchanged() {
        for k in 0..63 {
            assert_eq!(next_power_of_two(1 << k), Some(1 << k), "k = {k}");
        }
    }

    #[test]
    fn values_round_up() {
        assert_eq!(next_power_of_two(3), Some(4));
        assert_eq!(next_power_of_two(5), Some(8));
        assert_eq!(next_power_of_two(1000), Some(1024));
        assert_eq!(next_power_of_two((1 << 40) + 1), Some(1 << 41));
    }

    #[test]
    fn overflow_returns_none() {
        assert_eq!(next_power_of_two(1 << 63), Some(1 << 63));
        assert_eq!(next_power_of_two((1 << 63) + 1), None);
        assert_eq!(next_power_of_two(u64::MAX), None);
    }
    #[test]
    fn previous_power_rounds_down() {
        assert_eq!(previous_power_of_two(0), None);
        assert_eq!(previous_power_of_two(1), Some(1));
        assert_eq!(previous_power_of_two(7), Some(4));
        assert_eq!(previous_power_of_two(8), Some(8));
        assert_eq!(previous_power_of_two(u64::MAX), Some(1 << 63));
    }
}
