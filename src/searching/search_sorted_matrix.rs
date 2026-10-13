//! Search sorted matrix.
//!
//! A matrix whose rows are each sorted can be searched row by row. Each row is
//! checked with a binary search, and the first match is returned. Rows whose first
//! and last values exclude the target are skipped without searching them.
//!
//! This is simple and works for ragged rows. For matrices sorted both across rows
//! and down columns, `saddleback_search` is faster.
//!
//! - Time: O(m log n) for an m-by-n matrix, O(m) when rows are skipped
//! - Space: O(1)
use std::cmp::Ordering;

/// Returns `(row, column)` of an element equal to `target`, where every row is
/// sorted ascending. Rows whose range cannot contain `target` are skipped.
///
/// # Examples
///
/// ```
/// use algoforge::searching::search_sorted_matrix::search_sorted_matrix;
///
/// let m = vec![vec![1, 4, 7], vec![10, 13, 16]];
/// assert_eq!(search_sorted_matrix(&m, &13), Some((1, 1)));
/// assert_eq!(search_sorted_matrix(&m, &5), None);
/// ```
pub fn search_sorted_matrix<T: Ord>(matrix: &[Vec<T>], target: &T) -> Option<(usize, usize)> {
    matrix.iter().enumerate().find_map(|(r, row)| {
        let (first, last) = (row.first()?, row.last()?);
        if target < first || target > last {
            return None;
        }
        find_in_row(row, target).map(|c| (r, c))
    })
}

/// Binary search within one sorted row.
fn find_in_row<T: Ord>(row: &[T], target: &T) -> Option<usize> {
    let mut lo = 0;
    let mut hi = row.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match row[mid].cmp(target) {
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid,
            Ordering::Equal => return Some(mid),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_values_in_every_row() {
        let m = vec![vec![1, 4, 7], vec![10, 13, 16], vec![20, 22, 30]];
        assert_eq!(search_sorted_matrix(&m, &1), Some((0, 0)));
        assert_eq!(search_sorted_matrix(&m, &13), Some((1, 1)));
        assert_eq!(search_sorted_matrix(&m, &30), Some((2, 2)));
    }

    #[test]
    fn missing_values_return_none() {
        let m = vec![vec![1, 4, 7], vec![10, 13, 16]];
        for t in [0, 2, 8, 17] {
            assert_eq!(search_sorted_matrix(&m, &t), None);
        }
    }

    #[test]
    fn empty_matrix_and_empty_rows() {
        let none: Vec<Vec<i32>> = Vec::new();
        assert_eq!(search_sorted_matrix(&none, &1), None);
        let holes = vec![vec![], vec![2, 3], vec![]];
        assert_eq!(search_sorted_matrix(&holes, &3), Some((1, 1)));
    }

    #[test]
    fn ragged_rows_are_supported() {
        let m = vec![vec![1], vec![2, 5, 9, 12], vec![20]];
        assert_eq!(search_sorted_matrix(&m, &12), Some((1, 3)));
        assert_eq!(search_sorted_matrix(&m, &20), Some((2, 0)));
    }
    #[test]
    fn skipped_rows_do_not_hide_matches() {
        let m = vec![vec![1, 2], vec![50, 60], vec![3, 4, 5]];
        assert_eq!(search_sorted_matrix(&m, &5), Some((2, 2)));
        assert_eq!(search_sorted_matrix(&m, &55), None);
    }
}
