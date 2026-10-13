//! Digital root.

fn digit_sum(mut n: u64) -> u64 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

/// Returns the single digit reached by repeatedly summing the decimal digits of `n`.
pub fn digital_root(mut n: u64) -> u64 {
    while n >= 10 {
        n = digit_sum(n);
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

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
