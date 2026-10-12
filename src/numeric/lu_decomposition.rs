//! LU decomposition with partial pivoting.
//!
//! Factorises a square matrix as `P * A = L * U`: `L` is unit lower triangular,
//! `U` is upper triangular and `P` records the row swaps made by partial
//! pivoting. The factorisation is computed once in O(n^3) and then reused: each
//! right-hand side costs only O(n^2) to solve by forward and back substitution.
//! That makes it the better choice over plain Gaussian elimination when many
//! systems share the same matrix.
//!
//! The elimination multipliers are stored directly in `L`, so the factorisation
//! needs no extra storage beyond the two triangular factors and the permutation.
//!
//! - Time: O(n^3) to factorise, O(n^2) per [`Lu::solve`]
//! - Space: O(n^2)

const RELATIVE_SINGULAR_EPS: f64 = 1e-12;

/// The factorisation `P * A = L * U`, where `L` is unit lower triangular, `U` is
/// upper triangular and `P` is a row permutation.
#[derive(Debug, Clone, PartialEq)]
pub struct Lu {
    lower: Vec<Vec<f64>>,
    upper: Vec<Vec<f64>>,
    permutation: Vec<usize>,
}

impl Lu {
    /// The unit lower-triangular factor `L`.
    pub fn lower(&self) -> &[Vec<f64>] {
        &self.lower
    }

    /// The upper-triangular factor `U`.
    pub fn upper(&self) -> &[Vec<f64>] {
        &self.upper
    }

    /// Row permutation: row `i` of `P * A` is row `permutation()[i]` of `A`.
    pub fn permutation(&self) -> &[usize] {
        &self.permutation
    }

    /// Solves `A * x = b` using the factorisation. Returns `None` when `b` has the
    /// wrong length.
    pub fn solve(&self, b: &[f64]) -> Option<Vec<f64>> {
        let n = self.upper.len();
        if b.len() != n {
            return None;
        }
        // Forward substitution: L * y = P * b.
        let mut y: Vec<f64> = self.permutation.iter().map(|&p| b[p]).collect();
        for (i, row) in self.lower.iter().enumerate() {
            let s: f64 = row[..i].iter().zip(&y[..i]).map(|(l, v)| l * v).sum();
            y[i] -= s;
        }
        // Back substitution: U * x = y.
        let mut x = vec![0.0; n];
        for (i, row) in self.upper.iter().enumerate().rev() {
            let tail: f64 = row[i + 1..]
                .iter()
                .zip(&x[i + 1..])
                .map(|(u, v)| u * v)
                .sum();
            x[i] = (y[i] - tail) / row[i];
        }
        Some(x)
    }

    /// Rebuilds the original matrix `A` from the factors. Useful for checking a
    /// factorisation or for recovering `A` after the factors were transformed.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::numeric::lu_decomposition::lu_decompose;
    ///
    /// let a = vec![vec![0.0, 1.0], vec![2.0, 3.0]];
    /// let rebuilt = lu_decompose(&a).unwrap().reconstruct();
    /// assert_eq!(rebuilt, a);
    /// ```
    pub fn reconstruct(&self) -> Vec<Vec<f64>> {
        let n = self.upper.len();
        let mut a = vec![vec![0.0; n]; n];
        for (i, &original) in self.permutation.iter().enumerate() {
            a[original] = (0..n)
                .map(|j| (0..n).map(|k| self.lower[i][k] * self.upper[k][j]).sum())
                .collect();
        }
        a
    }
}

/// Factorises a square matrix `a` as `P * A = L * U`.
///
/// Returns `None` if `a` is not square or is singular. Singularity is judged
/// relative to the largest entry of `a`.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::lu_decomposition::lu_decompose;
///
/// // Solve 2x + y = 4 and x + 3y = 7 by reusing one factorisation.
/// let lu = lu_decompose(&[vec![2.0, 1.0], vec![1.0, 3.0]]).unwrap();
/// let x = lu.solve(&[4.0, 7.0]).unwrap();
/// assert!((x[0] - 1.0).abs() < 1e-12);
/// assert!((x[1] - 2.0).abs() < 1e-12);
///
/// assert!(lu_decompose(&[vec![1.0, 2.0], vec![2.0, 4.0]]).is_none());
/// ```
pub fn lu_decompose(a: &[Vec<f64>]) -> Option<Lu> {
    let n = a.len();
    if a.iter().any(|row| row.len() != n) {
        return None;
    }
    let scale = a.iter().flatten().fold(0.0_f64, |acc, &v| acc.max(v.abs()));
    let threshold = RELATIVE_SINGULAR_EPS * scale;

    let mut u = a.to_vec();
    let mut l = vec![vec![0.0; n]; n];
    let mut permutation: Vec<usize> = (0..n).collect();

    for col in 0..n {
        let pivot = (col..n).max_by(|&i, &j| u[i][col].abs().total_cmp(&u[j][col].abs()))?;
        if u[pivot][col].abs() <= threshold {
            return None;
        }
        if pivot != col {
            u.swap(col, pivot);
            l.swap(col, pivot);
            permutation.swap(col, pivot);
        }
        let (upper_part, lower_part) = u.split_at_mut(col + 1);
        let pivot_row = &upper_part[col];
        for (row, l_row) in lower_part.iter_mut().zip(l[col + 1..].iter_mut()) {
            let factor = row[col] / pivot_row[col];
            l_row[col] = factor;
            for (value, &p) in row[col..].iter_mut().zip(&pivot_row[col..]) {
                *value -= factor * p;
            }
        }
    }

    for (i, row) in l.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    Some(Lu {
        lower: l,
        upper: u,
        permutation,
    })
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

    fn matmul(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
        (0..a.len())
            .map(|i| {
                (0..b[0].len())
                    .map(|j| (0..b.len()).map(|k| a[i][k] * b[k][j]).sum())
                    .collect()
            })
            .collect()
    }

    fn sample() -> Vec<Vec<f64>> {
        vec![
            vec![2.0, 1.0, 1.0],
            vec![4.0, -6.0, 0.0],
            vec![-2.0, 7.0, 2.0],
        ]
    }

    #[test]
    fn factors_satisfy_p_a_equals_l_u() {
        let a = sample();
        let lu = lu_decompose(&a).unwrap();
        let pa: Vec<Vec<f64>> = lu.permutation().iter().map(|&p| a[p].clone()).collect();
        let product = matmul(lu.lower(), lu.upper());
        for (row_pa, row_lu) in pa.iter().zip(&product) {
            assert_close(row_lu, row_pa);
        }
    }

    #[test]
    fn lower_is_unit_triangular_and_upper_is_triangular() {
        let lu = lu_decompose(&sample()).unwrap();
        for i in 0..3 {
            assert!((lu.lower()[i][i] - 1.0).abs() < 1e-12);
            for j in i + 1..3 {
                assert_eq!(lu.lower()[i][j], 0.0);
            }
            for j in 0..i {
                assert_eq!(lu.upper()[i][j], 0.0);
            }
        }
    }

    #[test]
    fn solve_matches_known_solution() {
        // Choose x first, compute b = A x, then recover x from the factorisation.
        let a = sample();
        let x_true = [1.0, -2.0, 3.0];
        let b: Vec<f64> = a
            .iter()
            .map(|row| row.iter().zip(&x_true).map(|(c, v)| c * v).sum())
            .collect();
        let x = lu_decompose(&a).unwrap().solve(&b).unwrap();
        assert_close(&x, &x_true);
    }

    #[test]
    fn solve_rejects_wrong_length() {
        let lu = lu_decompose(&sample()).unwrap();
        assert_eq!(lu.solve(&[1.0, 2.0]), None);
    }

    #[test]
    fn singular_matrix_gives_none() {
        let a = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
        assert_eq!(lu_decompose(&a), None);
    }

    #[test]
    fn non_square_gives_none() {
        let a = vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]];
        assert_eq!(lu_decompose(&a), None);
    }

    #[test]
    fn pivoting_records_row_order() {
        let a = vec![vec![0.0, 1.0], vec![1.0, 0.0]];
        let lu = lu_decompose(&a).unwrap();
        assert_eq!(lu.permutation(), &[1, 0]);
    }

    #[test]
    fn reconstruct_recovers_original_matrix() {
        let a = sample();
        let rebuilt = lu_decompose(&a).unwrap().reconstruct();
        for (row_a, row_r) in a.iter().zip(&rebuilt) {
            assert_close(row_r, row_a);
        }
    }

    #[test]
    fn tiny_scale_is_not_mistaken_for_singular() {
        let a = vec![vec![2e-20, 1e-20], vec![1e-20, 3e-20]];
        let x = lu_decompose(&a).unwrap().solve(&[4e-20, 7e-20]).unwrap();
        assert_close(&x, &[1.0, 2.0]);
    }
}
