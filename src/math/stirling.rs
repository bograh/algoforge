//! Stirling numbers of the second kind.
//!
//! `S(n, k)` counts the ways to split `n` distinguishable items into `k`
//! non-empty unlabelled groups. Each item either starts a new group, which
//! contributes `S(n - 1, k - 1)`, or joins one of the `k` existing groups,
//! which contributes `k * S(n - 1, k)`. This gives
//! `S(n, k) = k * S(n - 1, k) + S(n - 1, k - 1)`. Summing a row over `k` gives
//! the Bell numbers.
//!
//! The recurrence fills a single row in place. Each entry depends only on the
//! entry above it and the one above-left, so updating from high `j` down to low
//! `j` reuses one buffer.
//!
//! - Time: O(n * k)
//! - Space: O(k)

/// Returns `S(n, k)`, the number of ways to partition `n` items into `k` non-empty sets.
///
/// Only columns up to `k` are computed, and every step is checked. Returns
/// `None` if an entry in those columns overflows `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::math::stirling::stirling2;
///
/// assert_eq!(stirling2(4, 2), Some(7));
/// assert_eq!(stirling2(40, 20), None);
/// ```
pub fn stirling2(n: usize, k: usize) -> Option<u64> {
    if k > n {
        return Some(0);
    }
    // row[j] holds S(i, j) for the current i; columns beyond k are never needed.
    let mut row = vec![0u64; k + 1];
    row[0] = 1;
    for i in 1..=n {
        for j in (1..=i.min(k)).rev() {
            row[j] = (j as u64).checked_mul(row[j])?.checked_add(row[j - 1])?;
        }
        row[0] = 0;
    }
    Some(row[k])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundary_values() {
        assert_eq!(stirling2(0, 0), Some(1));
        assert_eq!(stirling2(5, 0), Some(0));
        assert_eq!(stirling2(7, 1), Some(1));
        assert_eq!(stirling2(7, 7), Some(1));
    }

    #[test]
    fn small_known_values() {
        assert_eq!(stirling2(4, 2), Some(7));
        assert_eq!(stirling2(5, 3), Some(25));
        assert_eq!(stirling2(10, 5), Some(42_525));
    }

    #[test]
    fn zero_when_k_exceeds_n() {
        assert_eq!(stirling2(3, 5), Some(0));
    }

    #[test]
    fn overflow_is_reported_as_none() {
        assert_eq!(stirling2(60, 1), Some(1));
        assert_eq!(stirling2(40, 20), None);
    }

    #[test]
    fn rows_sum_to_bell_numbers() {
        // Bell numbers B(0..=6) = 1, 1, 2, 5, 15, 52, 203.
        let bell = [1u64, 1, 2, 5, 15, 52, 203];
        for (n, &b) in bell.iter().enumerate() {
            let sum: u64 = (0..=n).map(|k| stirling2(n, k).unwrap()).sum();
            assert_eq!(sum, b, "B({n})");
        }
    }
}
