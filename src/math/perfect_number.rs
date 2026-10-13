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
