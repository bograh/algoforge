//! Power iteration for the dominant eigenpair.

/// Estimates the eigenvalue of largest magnitude and its eigenvector for a square matrix.
///
/// Returns `None` for an empty or non-square matrix, or if the estimate does not settle
/// within `max_iter` iterations.
pub fn dominant_eigen(
    _matrix: &[Vec<f64>],
    _max_iter: usize,
    _tol: f64,
) -> Option<(f64, Vec<f64>)> {
    todo!()
}
