//! Perfect numbers.

/// Returns the sum of the proper divisors of `n` (all divisors except `n` itself).
///
/// Divisors are found in pairs `(d, n / d)` for `d` up to `sqrt(n)`. The sum is
/// `u128`, so it cannot overflow.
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
pub fn is_perfect(n: u64) -> bool {
    n > 1 && proper_divisor_sum(n) == u128::from(n)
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
