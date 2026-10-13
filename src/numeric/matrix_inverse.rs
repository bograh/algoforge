//! Inverse of a square matrix by Gauss-Jordan elimination.

const SINGULAR_EPS: f64 = 1e-12;

/// Returns the inverse of the square matrix `a`, or `None` if `a` is not square
/// or is singular.
pub fn inverse(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    if a.iter().any(|row| row.len() != n) {
        return None;
    }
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
        if m[pivot][col].abs() < SINGULAR_EPS {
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
}
