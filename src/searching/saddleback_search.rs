//! Saddleback search.
//!
//! Also known as the staircase or Ruler search. Start in the top-right corner. If
//! the value there is larger than the target, every value below it in the same
//! column is larger too, so the column is discarded. If it is smaller, every value
//! to its left in the same row is smaller, so the row is discarded. Each step
//! removes one row or one column, which gives a walk of at most rows + cols steps.
//!
//! The matrix must be rectangular, with rows and columns both sorted ascending.
//!
//! - Time: O(m + n) for an m-by-n matrix
//! - Space: O(1)
use std::cmp::Ordering;

/// Like [`saddleback_search`], but `cmp(x)` gives the ordering of element `x`
/// relative to the target.
pub fn saddleback_search_by<T, F>(matrix: &[Vec<T>], mut cmp: F) -> Option<(usize, usize)>
where
    F: FnMut(&T) -> Ordering,
{
    let cols = matrix.first()?.len();
    if cols == 0 {
        return None;
    }
    let (mut row, mut col) = (0, cols - 1);
    while row < matrix.len() {
        match cmp(&matrix[row][col]) {
            Ordering::Equal => return Some((row, col)),
            Ordering::Greater => {
                if col == 0 {
                    return None;
                }
                col -= 1;
            }
            Ordering::Less => row += 1,
        }
    }
    None
}

/// Finds `target` in a matrix sorted ascending along rows and columns.
///
/// # Examples
///
/// ```
/// use algoforge::searching::saddleback_search::saddleback_search;
///
/// let m = vec![vec![1, 4, 7], vec![2, 5, 8], vec![3, 6, 9]];
/// assert_eq!(saddleback_search(&m, &6), Some((2, 1)));
/// assert_eq!(saddleback_search(&m, &10), None);
/// ```
pub fn saddleback_search<T: Ord>(matrix: &[Vec<T>], target: &T) -> Option<(usize, usize)> {
    saddleback_search_by(matrix, |x| x.cmp(target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_cell_of_the_classic_matrix() {
        let m = vec![
            vec![1, 4, 7, 11, 15],
            vec![2, 5, 8, 12, 19],
            vec![3, 6, 9, 16, 22],
            vec![10, 13, 14, 17, 24],
            vec![18, 21, 23, 26, 30],
        ];
        for (r, row) in m.iter().enumerate() {
            for (c, value) in row.iter().enumerate() {
                assert_eq!(saddleback_search(&m, value), Some((r, c)));
            }
        }
    }

    #[test]
    fn missing_values_return_none() {
        let m = vec![vec![1, 4, 7], vec![2, 5, 8], vec![3, 6, 9]];
        for t in [0, 10, 11, -4] {
            assert_eq!(saddleback_search(&m, &t), None);
        }
    }

    #[test]
    fn empty_matrices_return_none() {
        let none: Vec<Vec<i32>> = Vec::new();
        assert_eq!(saddleback_search(&none, &1), None);
        let no_columns: Vec<Vec<i32>> = vec![vec![], vec![]];
        assert_eq!(saddleback_search(&no_columns, &1), None);
    }

    #[test]
    fn single_row_and_single_column() {
        assert_eq!(saddleback_search(&[vec![2, 4, 6]], &4), Some((0, 1)));
        assert_eq!(
            saddleback_search(&[vec![2], vec![4], vec![6]], &6),
            Some((2, 0))
        );
    }
    #[test]
    fn by_comparator_finds_matches() {
        let m = vec![vec![1, 3, 5], vec![2, 4, 6]];
        assert_eq!(saddleback_search_by(&m, |x| x.cmp(&4)), Some((1, 1)));
        assert_eq!(saddleback_search_by(&m, |x| x.cmp(&7)), None);
    }
}
