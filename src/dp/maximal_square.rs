//! Maximal square.

/// Returns the area of the largest square made only of `true` cells in `grid`.
///
/// Every row of `grid` is expected to have the same length.
pub fn maximal_square_area(grid: &[Vec<bool>]) -> usize {
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);
    // side[i][j] is the side of the largest all-true square whose bottom-right corner is (i, j).
    let mut side = vec![vec![0usize; cols]; rows];
    let mut best = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell {
                let up = if i > 0 { side[i - 1][j] } else { 0 };
                let left = if j > 0 { side[i][j - 1] } else { 0 };
                let diag = if i > 0 && j > 0 {
                    side[i - 1][j - 1]
                } else {
                    0
                };
                side[i][j] = 1 + up.min(left).min(diag);
                best = best.max(side[i][j]);
            }
        }
    }
    best * best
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
        assert_eq!(maximal_square_area(&[]), 0);
        assert_eq!(maximal_square_area(&grid(&["000", "000"])), 0);
    }

    #[test]
    fn single_cell() {
        assert_eq!(maximal_square_area(&grid(&["1"])), 1);
    }

    #[test]
    fn full_grid_is_one_square() {
        assert_eq!(maximal_square_area(&grid(&["111", "111", "111"])), 9);
    }

    #[test]
    fn classic_example() {
        let g = grid(&["10100", "10111", "11111", "10010"]);
        assert_eq!(maximal_square_area(&g), 4);
    }

    #[test]
    fn rectangles_do_not_count_as_squares() {
        assert_eq!(maximal_square_area(&grid(&["11111"])), 1);
        assert_eq!(maximal_square_area(&grid(&["1111", "1111"])), 4);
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
            assert_eq!(maximal_square_area(&g), brute(&g), "{g:?}");
        }
    }
}
