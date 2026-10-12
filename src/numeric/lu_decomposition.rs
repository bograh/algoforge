//! LU decomposition with partial pivoting.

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
        todo!()
    }

    /// The upper-triangular factor `U`.
    pub fn upper(&self) -> &[Vec<f64>] {
        todo!()
    }

    /// Row permutation: row `i` of `P * A` is row `permutation()[i]` of `A`.
    pub fn permutation(&self) -> &[usize] {
        todo!()
    }

    /// Solves `A * x = b` using the factorisation. Returns `None` when `b` has the
    /// wrong length.
    pub fn solve(&self, _b: &[f64]) -> Option<Vec<f64>> {
        todo!()
    }
}

/// Factorises a square matrix `a` as `P * A = L * U`.
///
/// Returns `None` if `a` is not square or is singular.
pub fn lu_decompose(_a: &[Vec<f64>]) -> Option<Lu> {
    todo!()
}
