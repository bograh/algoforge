//! Saddleback search.

use std::cmp::Ordering;

/// Finds `target` in a matrix sorted ascending along rows and columns.
pub fn saddleback_search<T: Ord>(matrix: &[Vec<T>], target: &T) -> Option<(usize, usize)> {
    let cols = matrix.first()?.len();
    if cols == 0 {
        return None;
    }
    // Start at the top-right corner and walk down-left like a staircase.
    let (mut row, mut col) = (0, cols - 1);
    while row < matrix.len() {
        match matrix[row][col].cmp(target) {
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
