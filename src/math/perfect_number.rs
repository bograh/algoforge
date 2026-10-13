//! Perfect numbers.
//!
//! A number is *perfect* when it equals the sum of its proper divisors, such as
//! `6 = 1 + 2 + 3`. Numbers whose proper-divisor sum is smaller are *deficient*,
//! and larger ones are *abundant*. The sum is computed by pairing each divisor
//! `d <= sqrt(n)` with its cofactor `n / d`, so only square-root many candidates
//! are tested.
//!
//! The sums are computed in `u128`, so they cannot overflow.
//!
//! - Time: O(sqrt(n)) per number
//! - Space: O(1)

use std::cmp::Ordering;

/// Returns the sum of the proper divisors of `n` (all divisors except `n` itself).
///
/// Divisors are found in pairs `(d, n / d)` for `d` up to `sqrt(n)`. The sum is
/// `u128`, so it cannot overflow.
///
/// # Examples
///
/// ```
/// use algoforge::math::perfect_number::proper_divisor_sum;
///
/// assert_eq!(proper_divisor_sum(12), 16);
/// ```
pub fn proper_divisor_sum(n: u64) -> u128 {
    if n < 2 {
        return 0;
    }
    let mut sum = 1u128;
    let mut d = 2u64;
    while d <= n / d {
        if n % d == 0 {
            sum += u128::from(d);
            let pair = n / d;
            if pair != d {
                sum += u128::from(pair);
            }
        }
        d += 1;
    }
    sum
}

/// Returns `true` if `n` equals the sum of its proper divisors.
///
/// # Examples
///
/// ```
/// use algoforge::math::perfect_number::is_perfect;
///
/// assert!(is_perfect(496));
/// assert!(!is_perfect(12));
/// ```
pub fn is_perfect(n: u64) -> bool {
    n > 1 && proper_divisor_sum(n) == u128::from(n)
}

/// How the proper-divisor sum of a number compares with the number itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Classification {
    /// The proper divisors sum to less than `n`.
    Deficient,
    /// The proper divisors sum to exactly `n`.
    Perfect,
    /// The proper divisors sum to more than `n`.
    Abundant,
}

/// Classifies `n`, or returns `None` for `0`, which has no divisors to speak of.
pub fn classify(n: u64) -> Option<Classification> {
    if n == 0 {
        return None;
    }
    Some(match proper_divisor_sum(n).cmp(&u128::from(n)) {
        Ordering::Less => Classification::Deficient,
        Ordering::Equal => Classification::Perfect,
        Ordering::Greater => Classification::Abundant,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisor_sums_of_small_numbers() {
        assert_eq!(proper_divisor_sum(0), 0);
        assert_eq!(proper_divisor_sum(1), 0);
        assert_eq!(proper_divisor_sum(12), 16);
        assert_eq!(proper_divisor_sum(15), 9);
    }

    #[test]
    fn perfect_numbers_below_ten_thousand() {
        let found: Vec<u64> = (1..10_000).filter(|&n| is_perfect(n)).collect();
        assert_eq!(found, [6, 28, 496, 8128]);
    }

    #[test]
    fn classification_of_examples() {
        assert_eq!(classify(0), None);
        assert_eq!(classify(1), Some(Classification::Deficient));
        assert_eq!(classify(8), Some(Classification::Deficient));
        assert_eq!(classify(12), Some(Classification::Abundant));
        assert_eq!(classify(28), Some(Classification::Perfect));
    }

    #[test]
    fn classify_agrees_with_is_perfect() {
        for n in 1..2000 {
            assert_eq!(is_perfect(n), classify(n) == Some(Classification::Perfect));
        }
    }

    #[test]
    fn non_perfect_neighbours() {
        assert!(!is_perfect(12));
        assert!(!is_perfect(1));
        assert!(!is_perfect(0));
    }

    #[test]
    fn large_even_perfect_number() {
        // 2^12 * (2^13 - 1), from a Mersenne prime.
        assert!(is_perfect(33_550_336));
    }
}
