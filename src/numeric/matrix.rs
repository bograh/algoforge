//! Dense row-major matrices of `f64`.

/// A dense matrix stored in row-major order.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl Matrix {
    /// Builds a `rows x cols` matrix from row-major `data`. Returns `None` if
    /// `data` does not hold exactly `rows * cols` values.
    pub fn new(_rows: usize, _cols: usize, _data: Vec<f64>) -> Option<Self> {
        todo!()
    }

    /// The `n x n` identity matrix.
    pub fn identity(_n: usize) -> Self {
        todo!()
    }

    /// Number of rows.
    pub fn rows(&self) -> usize {
        todo!()
    }

    /// Number of columns.
    pub fn cols(&self) -> usize {
        todo!()
    }

    /// The entry at `(row, col)`, or `None` when out of bounds.
    pub fn get(&self, _row: usize, _col: usize) -> Option<f64> {
        todo!()
    }

    /// Returns the transpose of this matrix.
    pub fn transpose(&self) -> Self {
        todo!()
    }

    /// Multiplies `self` by `other`. Returns `None` when the inner dimensions do
    /// not agree (`self.cols() != other.rows()`).
    pub fn multiply(&self, _other: &Matrix) -> Option<Matrix> {
        todo!()
    }
}
