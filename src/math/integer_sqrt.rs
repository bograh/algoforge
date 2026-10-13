//! Integer square root.
//!
//! Computes `floor(sqrt(n))` with integer arithmetic only, so there is no
//! rounding error from floating point. Newton's method refines an estimate
//! `x` by replacing it with `(x + n / x) / 2`. Starting above the root, the
//! estimate decreases monotonically until it reaches `floor(sqrt(n))`, and the
//! loop stops at the first step that no longer decreases.
//!
//! The arithmetic is done in `u128`, so the update `x + n / x` cannot overflow
//! even for `n` near `u64::MAX`.
//!
//! - Time: O(log log n) iterations after a good start, O(log n) in the worst case
//! - Space: O(1)

/// Returns the largest `r` with `r * r <= n`.
///
/// # Examples
///
/// ```
/// use algoforge::math::integer_sqrt::isqrt;
///
/// assert_eq!(isqrt(15), 3);
/// assert_eq!(isqrt(16), 4);
/// assert_eq!(isqrt(u64::MAX), 4_294_967_295);
/// ```
pub fn isqrt(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let n = u128::from(n);
    // Start from 2^ceil(bits / 2), which is at least sqrt(n), so the iteration
    // begins close to the answer instead of from n itself.
    let bits = 128 - n.leading_zeros();
    let mut x: u128 = 1 << bits.div_ceil(2);
    let mut y = (x + n / x) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_values() {
        let expected = [0, 1, 1, 1, 2, 2, 2, 2, 2, 3];
        for (n, &r) in expected.iter().enumerate() {
            assert_eq!(isqrt(n as u64), r, "isqrt({n})");
        }
    }

    #[test]
    fn floor_property_holds_below_ten_thousand() {
        for n in 0..10_000u64 {
            let r = u128::from(isqrt(n));
            assert!(r * r <= u128::from(n));
            assert!((r + 1) * (r + 1) > u128::from(n));
        }
    }

    #[test]
    fn perfect_squares_and_their_predecessors() {
        for k in [1u64, 1000, 65_535, 4_294_967_295] {
            assert_eq!(isqrt(k * k), k);
            assert_eq!(isqrt(k * k - 1), k - 1);
        }
    }

    #[test]
    fn powers_of_four_boundaries() {
        for shift in 0..32 {
            let p = 1u64 << (2 * shift);
            assert_eq!(isqrt(p), 1 << shift);
            assert_eq!(isqrt(p - 1), (1 << shift) - 1);
        }
    }

    #[test]
    fn largest_input() {
        assert_eq!(isqrt(u64::MAX), 4_294_967_295);
    }
}
