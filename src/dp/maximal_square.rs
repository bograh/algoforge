//! Maximal square.
//!
//! Finds the largest square of `true` cells in a boolean grid. Each cell records
//! the side of the largest all-true square that ends at it (bottom-right corner).
//! That side is one more than the smallest of the three neighbours above, to the
//! left and diagonally up-left, because any smaller square there would block it.
//!
//! - Time: O(rows * cols)
//! - Space: O(cols), one row of sides; the grid must be rectangular
/// Returns the area of the largest square made only of `true` cells in `grid`.
///
/// Returns `None` if the rows do not all have the same length.
///
/// # Examples
///
/// ```
/// use algoforge::dp::maximal_square::maximal_square_area;
///
/// let grid = vec![
///     vec![true, false, true],
///     vec![true, true, true],
///     vec![true, true, true],
/// ];
/// assert_eq!(maximal_square_area(&grid), Some(4));
/// ```
pub fn maximal_square_area(grid: &[Vec<bool>]) -> Option<usize> {
    let cols = grid.first().map_or(0, Vec::len);
    if grid.iter().any(|row| row.len() != cols) {
        return None;
    }
    // above[j] holds the side values of the previous row. Only that row is needed,
    // so the whole table collapses into a single vector of length `cols`.
    let mut above = vec![0usize; cols];
    let mut best = 0;
    for row in grid {
        // `left` is the side at (i, j - 1) and `diag` the side at (i - 1, j - 1).
        let (mut left, mut diag) = (0, 0);
        for (&cell, slot) in row.iter().zip(above.iter_mut()) {
            let up = *slot;
            let current = if cell { 1 + up.min(left).min(diag) } else { 0 };
            best = best.max(current);
            diag = up;
            left = current;
            *slot = current;
        }
    }
    Some(best * best)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Vec<Vec<bool>> {
        rows.iter()
            .map(|row| row.chars().map(|c| c == '1').collect())
            .collect()
    }

    /// Checks every top-left corner and size directly, for comparison.
    fn brute(grid: &[Vec<bool>]) -> usize {
        let rows = grid.len();
        let cols = grid.first().map_or(0, Vec::len);
        let mut best = 0;
        for top in 0..rows {
            for left in 0..cols {
                for size in 1..=rows.min(cols) {
                    if top + size > rows || left + size > cols {
                        break;
                    }
                    let all_true =
                        (top..top + size).all(|i| (left..left + size).all(|j| grid[i][j]));
                    if all_true {
                        best = best.max(size * size);
                    }
                }
            }
        }
        best
    }

    #[test]
    fn empty_and_all_false() {
        assert_eq!(maximal_square_area(&[]), Some(0));
        assert_eq!(maximal_square_area(&grid(&["000", "000"])), Some(0));
    }

    #[test]
    fn single_cell() {
        assert_eq!(maximal_square_area(&grid(&["1"])), Some(1));
    }

    #[test]
    fn full_grid_is_one_square() {
        assert_eq!(maximal_square_area(&grid(&["111", "111", "111"])), Some(9));
    }

    #[test]
    fn classic_example() {
        let g = grid(&["10100", "10111", "11111", "10010"]);
        assert_eq!(maximal_square_area(&g), Some(4));
    }

    #[test]
    fn rectangles_do_not_count_as_squares() {
        assert_eq!(maximal_square_area(&grid(&["11111"])), Some(1));
        assert_eq!(maximal_square_area(&grid(&["1111", "1111"])), Some(4));
    }

    #[test]
    fn ragged_rows_are_rejected() {
        let g = vec![vec![true, true], vec![true]];
        assert_eq!(maximal_square_area(&g), None);
    }

    #[test]
    fn matches_brute_force_on_pseudo_random_grids() {
        let mut state: u64 = 11;
        for rows in 1..=5 {
            let cols = rows + 1;
            let g: Vec<Vec<bool>> = (0..rows)
                .map(|_| {
                    (0..cols)
                        .map(|_| {
                            state = state
                                .wrapping_mul(6_364_136_223_846_793_005)
                                .wrapping_add(1_442_695_040_888_963_407);
                            (state >> 33) % 4 != 0
                        })
                        .collect()
                })
                .collect();
            assert_eq!(maximal_square_area(&g), Some(brute(&g)), "{g:?}");
        }
    }
}
