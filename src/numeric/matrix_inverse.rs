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
