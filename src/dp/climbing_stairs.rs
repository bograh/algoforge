//! Climbing stairs.
//!
//! Standing on step `k` you arrived either from step `k - 1` or from step
//! `k - 2`, so the number of ways satisfies the Fibonacci recurrence. Only the
//! two most recent totals are needed, which keeps the space constant. The count
//! for `n` stairs is the Fibonacci number F(n + 1), so it grows quickly:
//! [`checked_climbing_stairs`] reports when the value no longer fits in `u64`.
//!
//! - Time: O(n)
//! - Space: O(1)
//! - Zero stairs has exactly one way: take no steps

/// Returns the number of distinct ways to climb `n` stairs taking one or two steps.
///
/// # Examples
///
/// ```
/// use algoforge::dp::climbing_stairs::climbing_stairs;
///
/// assert_eq!(climbing_stairs(2), 2);
/// assert_eq!(climbing_stairs(10), 89);
/// ```
pub fn climbing_stairs(n: u32) -> u64 {
    // `previous` and `current` are the counts for the two most recent step totals.
    let mut previous = 1u64;
    let mut current = 1u64;
    for _ in 1..n {
        let next = previous + current;
        previous = current;
        current = next;
    }
    current
}

/// Like [`climbing_stairs`], but returns `None` when the count does not fit in `u64`.
///
/// The count for `n` is the Fibonacci number F(n + 1), which first overflows `u64`
/// at `n = 93`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::climbing_stairs::checked_climbing_stairs;
///
/// assert_eq!(checked_climbing_stairs(5), Some(8));
/// assert_eq!(checked_climbing_stairs(100), None);
/// ```
pub fn checked_climbing_stairs(n: u32) -> Option<u64> {
    let mut previous = 1u64;
    let mut current = 1u64;
    for _ in 1..n {
        let next = previous.checked_add(current)?;
        previous = current;
        current = next;
    }
    Some(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_stairs_has_one_way() {
        assert_eq!(climbing_stairs(0), 1);
    }

    #[test]
    fn first_few_values() {
        assert_eq!(climbing_stairs(1), 1);
        assert_eq!(climbing_stairs(2), 2);
        assert_eq!(climbing_stairs(3), 3);
        assert_eq!(climbing_stairs(4), 5);
    }

    #[test]
    fn larger_values_follow_fibonacci() {
        assert_eq!(climbing_stairs(5), 8);
        assert_eq!(climbing_stairs(10), 89);
        assert_eq!(climbing_stairs(20), 10946);
    }

    #[test]
    fn counts_are_monotonic() {
        // n = 0 and n = 1 both have exactly one way, so start strictly increasing at 1.
        let counts: Vec<u64> = (1..30).map(climbing_stairs).collect();
        assert!(counts.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn checked_matches_plain_for_small_n() {
        for n in 0..=40 {
            assert_eq!(checked_climbing_stairs(n), Some(climbing_stairs(n)));
        }
    }

    #[test]
    fn checked_reports_overflow_at_the_boundary() {
        assert!(checked_climbing_stairs(92).is_some());
        assert_eq!(checked_climbing_stairs(93), None);
        assert_eq!(checked_climbing_stairs(u32::MAX), None);
    }
}
