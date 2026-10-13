//! Catalan numbers.
//!
//! The Catalan numbers count many structures: balanced bracket sequences,
//! binary trees with `n` internal nodes, and ways to triangulate a convex
//! polygon with `n + 2` sides. They satisfy `C(n) = binomial(2n, n) / (n + 1)`
//! and the recurrence `C(k + 1) = C(k) * 2(2k + 1) / (k + 2)`.
//!
//! The recurrence is used here, so the computation needs no binomial table.
//! Every step yields an integer, which makes the division exact.
//!
//! - Time: O(n) multiplications and divisions
//! - Space: O(1)

/// Returns the `n`-th Catalan number, with `C(0) = 1`.
///
/// Returns `None` when the value does not fit in a `u64`, which happens from
/// `n = 35` onward.
///
/// # Examples
///
/// ```
/// use algoforge::math::catalan::catalan;
///
/// assert_eq!(catalan(4), Some(14));
/// assert_eq!(catalan(100), None);
/// ```
pub fn catalan(n: u64) -> Option<u64> {
    let mut c: u128 = 1;
    for k in 0..n {
        let k = u128::from(k);
        // C(k+1) = C(k) * 2(2k+1) / (k+2); the division is always exact.
        c = c.checked_mul(2)?.checked_mul(2 * k + 1)? / (k + 2);
    }
    u64::try_from(c).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_values() {
        let expected = [1, 1, 2, 5, 14, 42, 132, 429, 1430, 4862];
        for (n, &c) in expected.iter().enumerate() {
            assert_eq!(catalan(n as u64), Some(c), "C({n})");
        }
    }

    #[test]
    fn satisfies_convolution_recurrence() {
        for n in 0..15 {
            let sum: u64 = (0..=n)
                .map(|i| catalan(i).unwrap() * catalan(n - i).unwrap())
                .sum();
            assert_eq!(catalan(n + 1), Some(sum), "recurrence fails at {n}");
        }
    }

    #[test]
    fn twentieth_value() {
        assert_eq!(catalan(20), Some(6_564_120_420));
    }

    #[test]
    fn overflow_returns_none() {
        assert_eq!(catalan(100), None);
        assert_eq!(catalan(u64::MAX), None);
    }

    #[test]
    fn monotonically_increasing() {
        for n in 1..25 {
            assert!(catalan(n + 1).unwrap() > catalan(n).unwrap());
        }
    }
}
