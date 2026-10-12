//! LU decomposition with partial pivoting.

const SINGULAR_EPS: f64 = 1e-12;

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
}

/// Factorises a square matrix `a` as `P * A = L * U`.
///
/// Returns `None` if `a` is not square or is singular.
pub fn lu_decompose(a: &[Vec<f64>]) -> Option<Lu> {
    let n = a.len();
    if a.iter().any(|row| row.len() != n) {
        return None;
    }
    let mut u = a.to_vec();
    let mut l = vec![vec![0.0; n]; n];
    let mut permutation: Vec<usize> = (0..n).collect();

    for col in 0..n {
        let pivot = (col..n).max_by(|&i, &j| u[i][col].abs().total_cmp(&u[j][col].abs()))?;
        if u[pivot][col].abs() < SINGULAR_EPS {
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
