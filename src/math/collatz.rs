//! Collatz sequence.

/// Returns the number of steps for `n` to reach 1 under the Collatz map, or `None` for `0`.
///
/// The map sends an even `n` to `n / 2` and an odd `n` to `3n + 1`.
pub fn collatz_steps(mut n: u64) -> Option<u32> {
    if n == 0 {
        return None;
    }
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    Some(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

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
