//! Pascal's triangle.
//!
//! Entry `k` of row `n` is the binomial coefficient `C(n, k)`, and each entry is the
//! sum of the two entries above it. Rows are built from the previous row, so one
//! buffer holds the current row and is updated from right to left, which keeps the
//! old values needed for each sum.
//!
//! - Time: O(n^2) to build row n, O(rows^3) for the first `rows` rows
//! - Space: O(n) for a single row
//! - Overflow: all functions return `None` once an entry no longer fits in a `u64`

/// Returns row `n` of Pascal's triangle, where row 0 is `[1]`. Returns `None` on overflow.
///
/// # Examples
///
/// ```
/// use algoforge::math::pascal_triangle::row;
///
/// assert_eq!(row(4), Some(vec![1, 4, 6, 4, 1]));
/// ```
pub fn row(n: usize) -> Option<Vec<u64>> {
    // One buffer is updated in place, right to left, so each row needs no new allocation.
    let mut values = vec![1u64; n + 1];
    for m in 1..=n {
        for k in (1..m).rev() {
            values[k] = values[k].checked_add(values[k - 1])?;
        }
    }
    Some(values)
}

/// Returns the first `rows` rows of Pascal's triangle. Returns `None` on overflow.
pub fn triangle(rows: usize) -> Option<Vec<Vec<u64>>> {
    (0..rows).map(row).collect()
}

/// Returns the binomial coefficient `C(n, k)`, or `None` if `k > n` or on overflow.
///
/// # Examples
///
/// ```
/// use algoforge::math::pascal_triangle::binomial;
///
/// assert_eq!(binomial(5, 2), Some(10));
/// ```
pub fn binomial(n: usize, k: usize) -> Option<u64> {
    row(n)?.get(k).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_two_rows() {
        assert_eq!(row(0), Some(vec![1]));
        assert_eq!(row(1), Some(vec![1, 1]));
    }

    #[test]
    fn row_four() {
        assert_eq!(row(4), Some(vec![1, 4, 6, 4, 1]));
    }

    #[test]
    fn row_sums_to_power_of_two() {
        let sum: u64 = row(10).unwrap().iter().sum();
        assert_eq!(sum, 1024);
    }

    #[test]
    fn triangle_has_growing_rows() {
        let t = triangle(5).unwrap();
        assert_eq!(t.len(), 5);
        assert!(t.iter().enumerate().all(|(i, r)| r.len() == i + 1));
        assert!(triangle(0).unwrap().is_empty());
    }

    #[test]
    fn binomial_matches_row_entries() {
        assert_eq!(binomial(5, 2), Some(10));
        assert_eq!(binomial(3, 5), None);
    }

    #[test]
    fn in_place_row_matches_known_row_seven() {
        assert_eq!(row(7), Some(vec![1, 7, 21, 35, 35, 21, 7, 1]));
    }

    #[test]
    fn reports_overflow() {
        assert_eq!(row(70), None);
    }
}
