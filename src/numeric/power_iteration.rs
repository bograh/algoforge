//! Power iteration for the dominant eigenpair.
//!
//! Repeatedly multiplying a vector by the matrix and normalising it pulls the
//! vector towards the eigenvector with the largest-magnitude eigenvalue, provided
//! the starting vector has a component along it. The eigenvalue estimate is the
//! Rayleigh quotient `v . A v` for the unit vector `v`. Iteration stops when this
//! estimate changes by less than `tol`. Convergence is geometric with ratio
//! `|lambda_2 / lambda_1|`, so close eigenvalues converge slowly.
//!
//! - Time: O(n^2) per iteration for a dense n x n matrix
//! - Space: O(n)

/// Estimates the eigenvalue of largest magnitude and its eigenvector for a square matrix.
///
/// Returns `None` for an empty or non-square matrix, or if the estimate does not settle
/// within `max_iter` iterations.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::power_iteration::dominant_eigen;
///
/// let m = vec![vec![2.0, 0.0], vec![0.0, 1.0]];
/// let (lambda, _) = dominant_eigen(&m, 1000, 1e-12).unwrap();
/// assert!((lambda - 2.0).abs() < 1e-9);
/// ```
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
            return Some((next, orient(v)));
        }
        lambda = next;
    }
    None
}

/// Flips the sign so that the component with the largest magnitude is positive.
///
/// An eigenvector is only defined up to sign, and the iteration can settle on either.
fn orient(mut v: Vec<f64>) -> Vec<f64> {
    let pivot = v.iter().copied().fold(
        0.0_f64,
        |best, x| if x.abs() > best.abs() { x } else { best },
    );
    if pivot < 0.0 {
        for x in &mut v {
            *x = -*x;
        }
    }
    v
}

fn mat_vec(matrix: &[Vec<f64>], v: &[f64]) -> Vec<f64> {
    matrix.iter().map(|row| dot(row, v)).collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn diagonal_matrix_returns_largest_entry() {
        let m = vec![vec![2.0, 0.0], vec![0.0, 1.0]];
        let (lambda, v) = dominant_eigen(&m, 1000, 1e-12).unwrap();
        assert!(close(lambda, 2.0));
        assert!(close(v[0].abs(), 1.0));
        // The off-axis component decays like (1/2)^k, so it is only small, not tiny.
        assert!(v[1].abs() < 1e-5);
    }

    #[test]
    fn symmetric_matrix_with_eigenvalues_three_and_one() {
        let m = vec![vec![2.0, 1.0], vec![1.0, 2.0]];
        let (lambda, _) = dominant_eigen(&m, 1000, 1e-12).unwrap();
        assert!(close(lambda, 3.0));
    }

    #[test]
    fn negative_dominant_eigenvalue_is_found() {
        // Eigenvalues are -3 and 1, so the largest magnitude is -3 with eigenvector e1.
        let m = vec![vec![-3.0, 0.0], vec![0.0, 1.0]];
        let (lambda, v) = dominant_eigen(&m, 1000, 1e-12).unwrap();
        assert!(close(lambda, -3.0));
        assert!(close(v[0], 1.0));
    }

    #[test]
    fn zero_matrix_has_zero_eigenvalue() {
        let m = vec![vec![0.0, 0.0], vec![0.0, 0.0]];
        let (lambda, _) = dominant_eigen(&m, 10, 1e-12).unwrap();
        assert!(close(lambda, 0.0));
    }

    #[test]
    fn rejects_empty_and_non_square_input() {
        assert_eq!(dominant_eigen(&[], 10, 1e-9), None);
        let ragged = vec![vec![1.0, 2.0], vec![3.0]];
        assert_eq!(dominant_eigen(&ragged, 10, 1e-9), None);
    }

    #[test]
    fn gives_up_when_iterations_run_out() {
        let m = vec![vec![2.0, 1.0], vec![1.0, 2.0]];
        assert_eq!(dominant_eigen(&m, 0, 1e-12), None);
    }
}
