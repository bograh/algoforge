//! Digital root.
//!
//! The digital root of `n` is what remains after repeatedly replacing `n` by
//! the sum of its decimal digits, until a single digit is left. Repeated
//! summing preserves `n mod 9`, because `10 ≡ 1 (mod 9)` makes every digit
//! count the same as its value. The single-digit result is therefore the
//! unique value in `1..=9` congruent to `n` mod 9, except that `0` maps to `0`.
//!
//! The closed form `1 + (n - 1) % 9` gives that value directly, so no loop is
//! needed.
//!
//! - Time: O(1)
//! - Space: O(1)

/// Returns the single digit reached by repeatedly summing the decimal digits of `n`.
///
/// A number leaves the same remainder mod 9 as its digit sum, which gives the
/// closed form used here: `0` for `0`, otherwise `1 + (n - 1) % 9`.
///
/// # Examples
///
/// ```
/// use algoforge::math::digital_root::digital_root;
///
/// assert_eq!(digital_root(942), 6);
/// assert_eq!(digital_root(132_189), 6);
/// assert_eq!(digital_root(0), 0);
/// ```
pub fn digital_root(n: u64) -> u64 {
    if n == 0 {
        0
    } else {
        1 + (n - 1) % 9
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iterated_root(mut n: u64) -> u64 {
        while n >= 10 {
            let mut sum = 0;
            let mut m = n;
            while m > 0 {
                sum += m % 10;
                m /= 10;
            }
            n = sum;
        }
        n
    }

    #[test]
    fn closed_form_matches_iteration() {
        for n in (0..20_000).chain([u64::MAX - 1, u64::MAX]) {
            assert_eq!(digital_root(n), iterated_root(n), "mismatch at {n}");
        }
    }

    #[test]
    fn single_digits_are_fixed_points() {
        for d in 0..10 {
            assert_eq!(digital_root(d), d);
        }
    }

    #[test]
    fn multi_digit_examples() {
        assert_eq!(digital_root(16), 7);
        assert_eq!(digital_root(942), 6);
        assert_eq!(digital_root(132_189), 6);
    }

    #[test]
    fn largest_input() {
        assert_eq!(digital_root(u64::MAX), 6);
    }

    #[test]
    fn nonzero_results_are_in_one_to_nine() {
        for n in 1..5000 {
            let r = digital_root(n);
            assert!((1..=9).contains(&r), "root of {n} is {r}");
        }
    }
}
