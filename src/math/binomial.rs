//! Binomial coefficients.
//!
//! `n choose k` counts the `k`-element subsets of an `n`-element set. It is
//! computed with the multiplicative formula
//! `C(n, k) = prod_{i=1..k} (n - k + i) / i`, using the symmetry
//! `C(n, k) = C(n, n - k)` to keep `k` small. After step `i` the running value
//! is `C(n - k + i, i)`, an integer, so each division is exact.
//!
//! Intermediate values are kept in `u128`. A checked multiplication turns
//! overflow into `None`, so a result that does not fit in `u64` is reported
//! rather than wrapped.
//!
//! - Time: O(min(k, n - k)) multiplications and divisions
//! - Space: O(1)

/// Returns `n choose k`, or `0` when `k > n`.
///
/// Returns `None` when the coefficient does not fit in a `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::math::binomial::binomial;
///
/// assert_eq!(binomial(5, 2), Some(10));
/// assert_eq!(binomial(3, 4), Some(0));
/// assert_eq!(binomial(100, 50), None);
/// ```
pub fn binomial(n: u64, k: u64) -> Option<u64> {
    if k > n {
        return Some(0);
    }
    let k = k.min(n - k);
    let mut result: u128 = 1;
    for i in 1..=k {
        // After step i, result equals n-k+i choose i, so the division is exact.
        result = result.checked_mul(u128::from(n - k + i))? / u128::from(i);
    }
    u64::try_from(result).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_values() {
        assert_eq!(binomial(5, 2), Some(10));
        assert_eq!(binomial(4, 0), Some(1));
        assert_eq!(binomial(7, 7), Some(1));
    }

    #[test]
    fn k_greater_than_n_is_zero() {
        assert_eq!(binomial(3, 4), Some(0));
        assert_eq!(binomial(0, 1), Some(0));
    }

    #[test]
    fn poker_hands() {
        assert_eq!(binomial(52, 5), Some(2_598_960));
    }

    #[test]
    fn overflow_returns_none() {
        assert_eq!(binomial(100, 50), None);
        assert!(binomial(64, 32).is_some());
    }

    #[test]
    fn pascal_rule_holds() {
        for n in 1..=60 {
            for k in 1..n {
                let sum = binomial(n - 1, k - 1).unwrap() + binomial(n - 1, k).unwrap();
                assert_eq!(binomial(n, k), Some(sum));
            }
        }
    }
}
