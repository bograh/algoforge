//! Collatz sequence.
//!
//! The Collatz map sends an even `n` to `n / 2` and an odd `n` to `3n + 1`.
//! The conjecture that every positive start eventually reaches 1 is unproven,
//! but for any number that does reach 1, the number of steps is easy to count
//! by iterating the map.
//!
//! The step count is returned as `Option<u32>`: `None` for `0`, which the map
//! never reaches 1 from, and for any trajectory whose intermediate value would
//! overflow `u64`.
//!
//! - Time: O(steps) per call, which is small for practical inputs
//! - Space: O(1)

/// Returns the number of steps for `n` to reach 1 under the Collatz map, or `None` for `0`.
///
/// The map sends an even `n` to `n / 2` and an odd `n` to `3n + 1`. Returns
/// `None` as well if an intermediate value would not fit in a `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::math::collatz::collatz_steps;
///
/// assert_eq!(collatz_steps(6), Some(8));
/// assert_eq!(collatz_steps(27), Some(111));
/// assert_eq!(collatz_steps(0), None);
/// ```
pub fn collatz_steps(mut n: u64) -> Option<u32> {
    if n == 0 {
        return None;
    }
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 {
            n / 2
        } else {
            n.checked_mul(3)?.checked_add(1)?
        };
        steps += 1;
    }
    Some(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubling_adds_one_step() {
        for n in 1..500 {
            assert_eq!(collatz_steps(2 * n), collatz_steps(n).map(|s| s + 1));
        }
    }

    #[test]
    fn overflowing_trajectory_returns_none() {
        // u64::MAX is odd, so its first step is 3n + 1, which overflows.
        assert_eq!(collatz_steps(u64::MAX), None);
    }

    #[test]
    fn zero_has_no_sequence() {
        assert_eq!(collatz_steps(0), None);
    }

    #[test]
    fn small_values() {
        assert_eq!(collatz_steps(1), Some(0));
        assert_eq!(collatz_steps(2), Some(1));
        assert_eq!(collatz_steps(3), Some(7));
        assert_eq!(collatz_steps(6), Some(8));
    }

    #[test]
    fn twenty_seven_takes_111_steps() {
        assert_eq!(collatz_steps(27), Some(111));
    }

    #[test]
    fn every_value_below_one_thousand_reaches_one() {
        for n in 1..1000 {
            assert!(collatz_steps(n).is_some(), "{n} did not finish");
        }
    }
}
