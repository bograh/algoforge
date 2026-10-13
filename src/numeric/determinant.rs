//! Determinant of a square matrix.
//!
//! The determinant is computed by Gaussian elimination with partial pivoting. Row
//! swaps flip the sign, and the determinant is the product of the pivots in the
//! resulting upper-triangular form. A column whose remaining entries are all zero
//! means the matrix is singular, so the determinant is `0`.
//!
//! For integer matrices, [`determinant_exact`] uses the Bareiss algorithm instead.
//! It avoids division by non-integers, so the answer is exact rather than a
//! rounded floating-point result. Intermediate values stay minors of the input,
//! and overflow is reported as `None` instead of wrapping.
//!
//! - Time: O(n^3) for both functions
//! - Space: O(n^2) for the working copy

/// Returns the determinant of the square matrix `a`, or `None` if `a` is not
/// square. The determinant of the empty matrix is `1`.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::determinant::determinant;
///
/// let d = determinant(&[vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
/// assert!((d + 2.0).abs() < 1e-12);
/// assert_eq!(determinant(&[vec![1.0, 2.0]]), None);
/// ```
pub fn determinant(a: &[Vec<f64>]) -> Option<f64> {
    let n = a.len();
    if a.iter().any(|row| row.len() != n) {
        return None;
    }
    let mut m = a.to_vec();
    let mut det = 1.0;
    for col in 0..n {
        let pivot = (col..n).max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))?;
        if m[pivot][col] == 0.0 {
            return Some(0.0);
        }
        if pivot != col {
            m.swap(col, pivot);
            det = -det;
        }
        det *= m[col][col];
        let pivot_row = m[col].clone();
        for row in m.iter_mut().skip(col + 1) {
            let factor = row[col] / pivot_row[col];
            for (value, &p) in row[col..].iter_mut().zip(&pivot_row[col..]) {
                *value -= factor * p;
            }
        }
    }
    Some(det)
}

/// Exact determinant of an integer matrix using the Bareiss algorithm.
///
/// Every intermediate value is an exact minor of the input, so the division in
/// each step is exact and no rounding occurs. Arithmetic is done in `i128` with
/// checked operations. Returns `None` if `a` is not square or an intermediate
/// value overflows.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::determinant::determinant_exact;
///
/// let a = vec![vec![6, 1, 1], vec![4, -2, 5], vec![2, 8, 7]];
/// assert_eq!(determinant_exact(&a), Some(-306));
/// ```
pub fn determinant_exact(a: &[Vec<i64>]) -> Option<i128> {
    let n = a.len();
    if a.iter().any(|row| row.len() != n) {
        return None;
    }
    let mut m: Vec<Vec<i128>> = a
        .iter()
        .map(|row| row.iter().map(|&v| i128::from(v)).collect())
        .collect();
    let mut sign: i128 = 1;
    let mut prev: i128 = 1;
    for k in 0..n {
        if m[k][k] == 0 {
            let swap_with = (k + 1..n).find(|&i| m[i][k] != 0);
            match swap_with {
                Some(i) => {
                    m.swap(k, i);
                    sign = -sign;
                }
                None => return Some(0),
            }
        }
        let pivot = m[k][k];
        let pivot_row = m[k].clone();
        for row in m.iter_mut().skip(k + 1) {
            let factor = row[k];
            for (value, &p) in row[k + 1..].iter_mut().zip(&pivot_row[k + 1..]) {
                let lhs = value.checked_mul(pivot)?;
                let rhs = factor.checked_mul(p)?;
                *value = lhs.checked_sub(rhs)?.checked_div(prev)?;
            }
        }
        prev = pivot;
    }
    let last = m.last().and_then(|row| row.last()).copied().unwrap_or(1);
    Some(sign * last)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn empty_matrix_has_unit_determinant() {
        assert_eq!(determinant(&[]), Some(1.0));
    }

    #[test]
    fn one_by_one_is_the_entry() {
        assert_eq!(determinant(&[vec![-7.5]]), Some(-7.5));
    }

    #[test]
    fn two_by_two() {
        let d = determinant(&[vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
        assert!(close(d, -2.0));
    }

    #[test]
    fn three_by_three_with_known_value() {
        let a = vec![
            vec![6.0, 1.0, 1.0],
            vec![4.0, -2.0, 5.0],
            vec![2.0, 8.0, 7.0],
        ];
        assert!(close(determinant(&a).unwrap(), -306.0));
    }

    #[test]
    fn identity_has_determinant_one() {
        let a: Vec<Vec<f64>> = (0..4)
            .map(|i| (0..4).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
            .collect();
        assert!(close(determinant(&a).unwrap(), 1.0));
    }

    #[test]
    fn row_swap_flips_sign() {
        // A permutation matrix with one transposition has determinant -1.
        let a = vec![vec![0.0, 1.0], vec![1.0, 0.0]];
        assert!(close(determinant(&a).unwrap(), -1.0));
    }

    #[test]
    fn singular_matrix_has_zero_determinant() {
        let a = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
        assert_eq!(determinant(&a), Some(0.0));
    }

    #[test]
    fn non_square_gives_none() {
        assert_eq!(determinant(&[vec![1.0, 2.0, 3.0]]), None);
    }

    #[test]
    fn exact_matches_float_on_integer_matrix() {
        let a = vec![vec![6, 1, 1], vec![4, -2, 5], vec![2, 8, 7]];
        assert_eq!(determinant_exact(&a), Some(-306));
    }

    #[test]
    fn exact_handles_zero_leading_entry() {
        let a = vec![vec![0, 2, 1], vec![1, 0, 3], vec![4, 5, 0]];
        assert_eq!(determinant_exact(&a), Some(29));
    }

    #[test]
    fn exact_detects_overflow() {
        // The diagonal product of three i64::MAX values does not fit in i128.
        let max = i64::MAX;
        let a = vec![vec![max, 0, 0], vec![0, max, 0], vec![0, 0, max]];
        assert_eq!(determinant_exact(&a), None);
    }
}
