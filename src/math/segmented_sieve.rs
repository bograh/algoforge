//! Segmented sieve of Eratosthenes.
//!
//! Finds the primes in an arbitrary window `[low, high]` without sieving from
//! zero. Composites in the window are crossed out using only the primes up to
//! `sqrt(high)`. Those base primes are found with a small trial-division pass,
//! so the algorithm needs no external state.
//!
//! For each base prime `p`, the first multiple to clear is the larger of
//! `p * p` and the first multiple of `p` that is at least `low`. Every multiple
//! after that is `p` apart. Arithmetic is done in `u128` so that `high` near
//! `u64::MAX` cannot overflow.
//!
//! - Time: O((high - low) log log high + sqrt(high))
//! - Space: O(high - low) flags for the window, plus the output vector

/// Integer square root: the largest `r` with `r * r <= n`.
fn isqrt(n: u64) -> u64 {
    let mut r = (n as f64).sqrt() as u64;
    while u128::from(r) * u128::from(r) > u128::from(n) {
        r -= 1;
    }
    while u128::from(r + 1) * u128::from(r + 1) <= u128::from(n) {
        r += 1;
    }
    r
}

/// Returns every prime `p` with `low <= p <= high`, in ascending order.
///
/// Returns an empty vector when `high < low`. The window is stored as one flag
/// per integer, so memory grows with `high - low`.
///
/// # Examples
///
/// ```
/// use algoforge::math::segmented_sieve::segmented_sieve;
///
/// assert_eq!(segmented_sieve(10, 30), [11, 13, 17, 19, 23, 29]);
/// assert!(segmented_sieve(24, 28).is_empty());
/// ```
pub fn segmented_sieve(low: u64, high: u64) -> Vec<u64> {
    if high < low {
        return Vec::new();
    }
    let width = (high - low) as usize + 1;
    let mut is_prime = vec![true; width];

    // Every composite in the window has a prime factor no larger than sqrt(high).
    let root = isqrt(high);
    let base_primes = (2..=root).filter(|&n| (2..).take_while(|d| d * d <= n).all(|d| n % d != 0));
    for p in base_primes {
        let first_multiple = u128::from(low).div_ceil(u128::from(p)) * u128::from(p);
        let start = first_multiple.max(u128::from(p) * u128::from(p));
        let mut m = start;
        while m <= u128::from(high) {
            is_prime[(m - u128::from(low)) as usize] = false;
            m += u128::from(p);
        }
    }
    // 0 and 1 are not prime, but they would survive the sieve above.
    for value in low..=high.min(1) {
        is_prime[(value - low) as usize] = false;
    }
    (0..width)
        .filter(|&i| is_prime[i])
        .map(|i| low + i as u64)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_prime(n: u64) -> bool {
        n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
    }

    #[test]
    fn primes_between_ten_and_fifty() {
        assert_eq!(
            segmented_sieve(10, 50),
            [11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47]
        );
    }

    #[test]
    fn matches_trial_division_on_a_window() {
        let expected: Vec<u64> = (1000..=2000).filter(|&n| is_prime(n)).collect();
        assert_eq!(segmented_sieve(1000, 2000), expected);
    }

    #[test]
    fn zero_and_one_are_excluded() {
        assert_eq!(segmented_sieve(0, 10), [2, 3, 5, 7]);
        assert_eq!(segmented_sieve(1, 2), [2]);
    }

    #[test]
    fn single_point_segments() {
        assert_eq!(segmented_sieve(7, 7), [7]);
        assert!(segmented_sieve(8, 8).is_empty());
    }

    #[test]
    fn empty_when_range_is_reversed() {
        assert!(segmented_sieve(10, 5).is_empty());
    }

    #[test]
    fn window_far_from_zero() {
        let (low, high) = (1_000_000_000, 1_000_000_200);
        let expected: Vec<u64> = (low..=high).filter(|&n| is_prime(n)).collect();
        let found = segmented_sieve(low, high);
        assert_eq!(found, expected);
        assert!(found.contains(&1_000_000_007));
    }
}
