//! Gaussian elimination for linear systems.

const SINGULAR_EPS: f64 = 1e-12;

/// Solves `a * x = b` for `x` by Gaussian elimination with partial pivoting.
///
/// Returns `None` if `a` is not square, does not match `b`, or is singular.
pub fn gaussian_elimination(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let n = a.len();
    if b.len() != n || a.iter().any(|row| row.len() != n) {
        return None;
    }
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
        if m[pivot_row][col].abs() < SINGULAR_EPS {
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
