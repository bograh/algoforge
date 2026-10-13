//! Inverse of a square matrix by Gauss-Jordan elimination.
//!
//! Gauss-Jordan elimination runs on the augmented matrix `[A | I]`. Each column is
//! scaled so its pivot becomes one, then cleared in every other row, not just the
//! rows below it as in plain elimination. When the left half reaches the identity,
//! the right half holds `A^-1`. Partial pivoting keeps the pivots large.
//!
//! A pivot negligible compared with the matrix scale means `A` is singular and the
//! function returns `None`. [`max_residual`] measures how far `A * inv` is from the
//! identity, which is a cheap check on an inverse computed in floating point.
//!
//! Explicit inverses are rarely needed for solving systems. When the right-hand
//! side is known in advance, [`crate::numeric::gaussian_elimination`] is cheaper
//! and more accurate.
//!
//! - Time: O(n^3) for the inverse, O(n^3) for each residual check
//! - Space: O(n^2)

/// Relative pivot threshold: a pivot below this fraction of the largest matrix
/// entry is treated as zero.
const RELATIVE_SINGULAR_EPS: f64 = 1e-12;

/// Returns the inverse of the square matrix `a`, or `None` if `a` is not square
/// or is singular. Singularity is judged relative to the largest entry of `a`.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::matrix_inverse::inverse;
///
/// let a = vec![vec![4.0, 7.0], vec![2.0, 6.0]];
/// let inv = inverse(&a).unwrap();
/// assert!((inv[0][0] - 0.6).abs() < 1e-12);
/// assert!((inv[1][1] - 0.4).abs() < 1e-12);
///
/// assert!(inverse(&[vec![1.0, 2.0], vec![2.0, 4.0]]).is_none());
/// ```
pub fn inverse(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    if a.iter().any(|row| row.len() != n) {
        return None;
    }
    let scale = a.iter().flatten().fold(0.0_f64, |acc, &v| acc.max(v.abs()));
    let threshold = RELATIVE_SINGULAR_EPS * scale;

    // Work on the augmented matrix [A | I].
    let mut m: Vec<Vec<f64>> = a
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let mut augmented = row.clone();
            augmented.extend((0..n).map(|j| if i == j { 1.0 } else { 0.0 }));
            augmented
        })
        .collect();

    for col in 0..n {
        let pivot = (col..n).max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))?;
        if m[pivot][col].abs() <= threshold {
            return None;
        }
        m.swap(col, pivot);
        let p = m[col][col];
        for value in m[col].iter_mut() {
            *value /= p;
        }
        let pivot_row = m[col].clone();
        for (i, row) in m.iter_mut().enumerate() {
            if i != col {
                let factor = row[col];
                for (value, &pv) in row.iter_mut().zip(&pivot_row) {
                    *value -= factor * pv;
                }
            }
        }
    }
    Some(m.into_iter().map(|row| row[n..].to_vec()).collect())
}

/// Largest absolute entry of `a * inv - I`, a measure of how well `inv` inverts
/// `a`. Returns `None` if the shapes are not square and equal.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::matrix_inverse::{inverse, max_residual};
///
/// let a = vec![vec![4.0, 7.0], vec![2.0, 6.0]];
/// let inv = inverse(&a).unwrap();
/// assert!(max_residual(&a, &inv).unwrap() < 1e-9);
/// ```
pub fn max_residual(a: &[Vec<f64>], inv: &[Vec<f64>]) -> Option<f64> {
    let n = a.len();
    if inv.len() != n || a.iter().chain(inv).any(|row| row.len() != n) {
        return None;
    }
    let mut worst = 0.0_f64;
    for (i, a_row) in a.iter().enumerate() {
        for j in 0..n {
            let entry: f64 = a_row
                .iter()
                .zip(inv)
                .map(|(&aik, inv_row)| aik * inv_row[j])
                .sum();
            let target = if i == j { 1.0 } else { 0.0 };
            worst = worst.max((entry - target).abs());
        }
    }
    Some(worst)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_matrix_close(actual: &[Vec<f64>], expected: &[Vec<f64>]) {
        assert_eq!(actual.len(), expected.len());
        for (ra, re) in actual.iter().zip(expected) {
            assert_eq!(ra.len(), re.len());
            for (x, y) in ra.iter().zip(re) {
                assert!((x - y).abs() < 1e-9, "{x} != {y}");
            }
        }
    }

    fn product(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
        (0..a.len())
            .map(|i| {
                (0..b[0].len())
                    .map(|j| (0..b.len()).map(|k| a[i][k] * b[k][j]).sum())
                    .collect()
            })
            .collect()
    }

    #[test]
    fn inverts_two_by_two() {
        // A = [[4, 7], [2, 6]] has det 10, so A^-1 = [[0.6, -0.7], [-0.2, 0.4]].
        let a = vec![vec![4.0, 7.0], vec![2.0, 6.0]];
        let inv = inverse(&a).unwrap();
        assert_matrix_close(&inv, &[vec![0.6, -0.7], vec![-0.2, 0.4]]);
    }

    #[test]
    fn product_with_original_is_identity() {
        let a = vec![
            vec![2.0, -1.0, 0.0],
            vec![-1.0, 2.0, -1.0],
            vec![0.0, -1.0, 2.0],
        ];
        let inv = inverse(&a).unwrap();
        let identity: Vec<Vec<f64>> = (0..3)
            .map(|i| (0..3).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
            .collect();
        assert_matrix_close(&product(&a, &inv), &identity);
    }

    #[test]
    fn inverse_of_inverse_is_original() {
        let a = vec![vec![0.0, 2.0], vec![1.0, 1.0]];
        let back = inverse(&inverse(&a).unwrap()).unwrap();
        assert_matrix_close(&back, &a);
    }

    #[test]
    fn singular_matrix_gives_none() {
        let a = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
        assert_eq!(inverse(&a), None);
    }

    #[test]
    fn non_square_gives_none() {
        assert_eq!(inverse(&[vec![1.0, 2.0]]), None);
    }

    #[test]
    fn empty_matrix_inverts_to_empty() {
        assert_eq!(inverse(&[]), Some(vec![]));
    }

    #[test]
    fn tiny_scale_is_not_mistaken_for_singular() {
        let a = vec![vec![4e-20, 7e-20], vec![2e-20, 6e-20]];
        let inv = inverse(&a).unwrap();
        // The inverse of a * 1e-20 is (A^-1) * 1e20, so rescale before comparing.
        let rescaled: Vec<Vec<f64>> = inv
            .iter()
            .map(|row| row.iter().map(|v| v * 1e-20).collect())
            .collect();
        assert_matrix_close(&rescaled, &[vec![0.6, -0.7], vec![-0.2, 0.4]]);
    }

    #[test]
    fn residual_is_tiny_for_a_good_inverse() {
        let a = vec![vec![4.0, 7.0], vec![2.0, 6.0]];
        let inv = inverse(&a).unwrap();
        assert!(max_residual(&a, &inv).unwrap() < 1e-9);
    }

    #[test]
    fn residual_rejects_wrong_shapes() {
        let a = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
        assert_eq!(max_residual(&a, &[vec![1.0]]), None);
    }
}
