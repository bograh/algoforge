//! Gaussian elimination for linear systems.
//!
//! Solves `A x = b` in two phases. The forward phase reduces the augmented matrix
//! `[A | b]` to upper-triangular form, choosing the largest remaining entry in
//! each column as the pivot (partial pivoting) to limit round-off growth. The
//! back-substitution phase then solves for the unknowns from the last row up.
//!
//! A pivot that is negligible relative to the matrix scale means the matrix is
//! singular (or nearly so), and the function returns `None`.
//!
//! - Time: O(n^3) for an `n x n` system
//! - Space: O(n^2) for the working copy of the augmented matrix

/// Relative pivot threshold: a pivot below this fraction of the largest matrix
/// entry is treated as zero.
const RELATIVE_SINGULAR_EPS: f64 = 1e-12;

/// Solves `a * x = b` for `x` by Gaussian elimination with partial pivoting.
///
/// Returns `None` if `a` is not square, does not match `b`, or is singular.
/// Singularity is judged relative to the largest entry of `a`, so scaling the
/// whole system does not change the answer.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::gaussian_elimination::gaussian_elimination;
///
/// // 2x + y = 4 and x + 3y = 7.
/// let a = vec![vec![2.0, 1.0], vec![1.0, 3.0]];
/// let x = gaussian_elimination(&a, &[4.0, 7.0]).unwrap();
/// assert!((x[0] - 1.0).abs() < 1e-12);
/// assert!((x[1] - 2.0).abs() < 1e-12);
///
/// // A row of zeros makes the system singular.
/// let singular = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
/// assert_eq!(gaussian_elimination(&singular, &[1.0, 2.0]), None);
/// ```
pub fn gaussian_elimination(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let n = a.len();
    if b.len() != n || a.iter().any(|row| row.len() != n) {
        return None;
    }
    let scale = a.iter().flatten().fold(0.0_f64, |acc, &v| acc.max(v.abs()));
    let threshold = RELATIVE_SINGULAR_EPS * scale;

    let mut m: Vec<Vec<f64>> = a
        .iter()
        .zip(b)
        .map(|(row, &bi)| {
            let mut augmented = row.clone();
            augmented.push(bi);
            augmented
        })
        .collect();

    for col in 0..n {
        let pivot_row = (col..n).max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))?;
        if m[pivot_row][col].abs() <= threshold {
            return None;
        }
        m.swap(col, pivot_row);
        let pivot = m[col].clone();
        for row in m.iter_mut().skip(col + 1) {
            let factor = row[col] / pivot[col];
            for (value, &p) in row[col..].iter_mut().zip(&pivot[col..]) {
                *value -= factor * p;
            }
        }
    }

    let mut x = vec![0.0; n];
    for row in (0..n).rev() {
        let tail: f64 = (row + 1..n).map(|k| m[row][k] * x[k]).sum();
        x[row] = (m[row][n] - tail) / m[row][row];
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());
        for (x, y) in actual.iter().zip(expected) {
            assert!((x - y).abs() < 1e-9, "{x} != {y}");
        }
    }

    #[test]
    fn solves_two_by_two() {
        // 2x + y = 4 and x + 3y = 7 have the solution (1, 2).
        let a = vec![vec![2.0, 1.0], vec![1.0, 3.0]];
        let x = gaussian_elimination(&a, &[4.0, 7.0]).unwrap();
        assert_close(&x, &[1.0, 2.0]);
    }

    #[test]
    fn solves_three_by_three() {
        let a = vec![
            vec![2.0, 1.0, -1.0],
            vec![-3.0, -1.0, 2.0],
            vec![-2.0, 1.0, 2.0],
        ];
        let x = gaussian_elimination(&a, &[8.0, -11.0, -3.0]).unwrap();
        assert_close(&x, &[2.0, 3.0, -1.0]);
    }

    #[test]
    fn pivoting_handles_zero_leading_entry() {
        let a = vec![vec![0.0, 1.0], vec![1.0, 0.0]];
        let x = gaussian_elimination(&a, &[2.0, 3.0]).unwrap();
        assert_close(&x, &[3.0, 2.0]);
    }

    #[test]
    fn singular_matrix_gives_none() {
        let a = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
        assert_eq!(gaussian_elimination(&a, &[1.0, 2.0]), None);
    }

    #[test]
    fn mismatched_shapes_give_none() {
        let a = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
        assert_eq!(gaussian_elimination(&a, &[1.0]), None);
        let ragged = vec![vec![1.0, 0.0], vec![0.0]];
        assert_eq!(gaussian_elimination(&ragged, &[1.0, 1.0]), None);
    }

    #[test]
    fn empty_system_has_empty_solution() {
        assert_eq!(gaussian_elimination(&[], &[]), Some(vec![]));
    }

    #[test]
    fn tiny_scale_is_not_mistaken_for_singular() {
        // Every entry is 1e-20, yet the system is perfectly well conditioned.
        let a = vec![vec![2e-20, 1e-20], vec![1e-20, 3e-20]];
        let x = gaussian_elimination(&a, &[4e-20, 7e-20]).unwrap();
        assert_close(&x, &[1.0, 2.0]);
    }

    #[test]
    fn zero_matrix_gives_none() {
        let a = vec![vec![0.0, 0.0], vec![0.0, 0.0]];
        assert_eq!(gaussian_elimination(&a, &[0.0, 0.0]), None);
    }
}
