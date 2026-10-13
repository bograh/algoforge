//! Power iteration for the dominant eigenpair.

/// Estimates the eigenvalue of largest magnitude and its eigenvector for a square matrix.
///
/// Returns `None` for an empty or non-square matrix, or if the estimate does not settle
/// within `max_iter` iterations.
pub fn dominant_eigen(matrix: &[Vec<f64>], max_iter: usize, tol: f64) -> Option<(f64, Vec<f64>)> {
    let n = matrix.len();
    if n == 0 || matrix.iter().any(|row| row.len() != n) {
        return None;
    }
    let mut v = vec![1.0 / (n as f64).sqrt(); n];
    let mut lambda = 0.0;
    for _ in 0..max_iter {
        let w = mat_vec(matrix, &v);
        let norm = dot(&w, &w).sqrt();
        if norm < f64::EPSILON {
            // The matrix maps this vector to zero, so zero is an eigenvalue.
            return Some((0.0, v));
        }
        // With v of unit length, the Rayleigh quotient v . A v estimates the eigenvalue.
        let next = dot(&v, &w);
        v = w.iter().map(|x| x / norm).collect();
        if (next - lambda).abs() < tol {
            return Some((next, v));
        }
        lambda = next;
    }
    None
}

fn mat_vec(matrix: &[Vec<f64>], v: &[f64]) -> Vec<f64> {
    matrix.iter().map(|row| dot(row, v)).collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
