//! Integer square root.

/// Returns the largest `r` with `r * r <= n`.
pub fn isqrt(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let n = u128::from(n);
    // Newton's iteration decreases monotonically from any start above the root.
    let mut x = n;
    let mut y = (x + 1) / 2;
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
    fn largest_input() {
        assert_eq!(isqrt(u64::MAX), 4_294_967_295);
    }
}
