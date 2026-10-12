//! Dense row-major matrices of `f64`.
//!
//! [`Matrix`] stores its `rows * cols` entries in one contiguous row-major
//! `Vec<f64>`. Shapes are checked at construction and at every operation that
//! combines two matrices, so the operations return `Option` instead of panicking
//! when the dimensions disagree.
//!
//! Multiplication uses the `i-k-j` loop order, which keeps the inner loop over
//! contiguous memory. [`Matrix::pow`] applies repeated squaring, so `A^n` takes
//! O(log n) matrix products.
//!
//! - [`Matrix::multiply`]: O(m * k * n) time, O(m * n) space for an `m x k` by
//!   `k x n` product
//! - [`Matrix::pow`]: O(n^3 log e) time for an `n x n` matrix and exponent `e`
//! - [`Matrix::transpose`]: O(m * n) time and space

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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::numeric::matrix::Matrix;
    ///
    /// let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
    /// assert_eq!(m.get(1, 0), Some(3.0));
    /// assert!(Matrix::new(2, 2, vec![1.0]).is_none());
    /// ```
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Option<Self> {
        if data.len() != rows * cols {
            return None;
        }
        Some(Self { rows, cols, data })
    }

    /// The `n x n` identity matrix.
    pub fn identity(n: usize) -> Self {
        let mut data = vec![0.0; n * n];
        for i in 0..n {
            data[i * n + i] = 1.0;
        }
        Self {
            rows: n,
            cols: n,
            data,
        }
    }

    /// Number of rows.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Number of columns.
    pub fn cols(&self) -> usize {
        self.cols
    }

    /// The entry at `(row, col)`, or `None` when out of bounds.
    pub fn get(&self, row: usize, col: usize) -> Option<f64> {
        if row < self.rows && col < self.cols {
            Some(self.data[row * self.cols + col])
        } else {
            None
        }
    }

    /// Returns the transpose of this matrix.
    pub fn transpose(&self) -> Self {
        let mut data = Vec::with_capacity(self.data.len());
        for c in 0..self.cols {
            for r in 0..self.rows {
                data.push(self.data[r * self.cols + c]);
            }
        }
        Self {
            rows: self.cols,
            cols: self.rows,
            data,
        }
    }

    /// Multiplies `self` by `other`. Returns `None` when the inner dimensions do
    /// not agree (`self.cols() != other.rows()`).
    ///
    /// The loop runs in `i-k-j` order so the inner loop walks both `other` and the
    /// output row contiguously, which is much friendlier to the cache than the
    /// textbook `i-j-k` order.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::numeric::matrix::Matrix;
    ///
    /// let a = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
    /// let b = Matrix::new(3, 2, vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0]).unwrap();
    /// let c = a.multiply(&b).unwrap();
    /// assert_eq!(c, Matrix::new(2, 2, vec![58.0, 64.0, 139.0, 154.0]).unwrap());
    /// ```
    pub fn multiply(&self, other: &Matrix) -> Option<Matrix> {
        if self.cols != other.rows {
            return None;
        }
        let width = other.cols;
        let mut data = vec![0.0; self.rows * width];
        for i in 0..self.rows {
            let out_row = &mut data[i * width..(i + 1) * width];
            for k in 0..self.cols {
                let a = self.data[i * self.cols + k];
                let b_row = &other.data[k * width..(k + 1) * width];
                for (out, &b) in out_row.iter_mut().zip(b_row) {
                    *out += a * b;
                }
            }
        }
        Some(Matrix {
            rows: self.rows,
            cols: width,
            data,
        })
    }

    /// Raises a square matrix to the non-negative integer power `exp` by
    /// repeated squaring. `pow(0)` is the identity. Returns `None` if the matrix
    /// is not square.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::numeric::matrix::Matrix;
    ///
    /// // The Fibonacci numbers appear in the top-right corner of M^n.
    /// let fib = Matrix::new(2, 2, vec![1.0, 1.0, 1.0, 0.0]).unwrap();
    /// let f10 = fib.pow(10).unwrap().get(0, 1);
    /// assert_eq!(f10, Some(55.0));
    /// ```
    pub fn pow(&self, mut exp: u32) -> Option<Matrix> {
        if self.rows != self.cols {
            return None;
        }
        let mut result = Matrix::identity(self.rows);
        let mut base = self.clone();
        while exp > 0 {
            if exp & 1 == 1 {
                result = result.multiply(&base)?;
            }
            exp >>= 1;
            if exp > 0 {
                base = base.multiply(&base)?;
            }
        }
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(rows: usize, cols: usize, data: &[f64]) -> Matrix {
        Matrix::new(rows, cols, data.to_vec()).unwrap()
    }

    #[test]
    fn new_checks_data_length() {
        assert!(Matrix::new(2, 2, vec![1.0; 4]).is_some());
        assert_eq!(Matrix::new(2, 2, vec![1.0; 3]), None);
    }

    #[test]
    fn get_is_bounds_checked() {
        let a = m(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(a.get(1, 2), Some(6.0));
        assert_eq!(a.get(2, 0), None);
        assert_eq!(a.get(0, 3), None);
    }

    #[test]
    fn identity_is_neutral_for_multiplication() {
        let a = m(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let product = a.multiply(&Matrix::identity(2)).unwrap();
        assert_eq!(product, a);
    }

    #[test]
    fn multiplies_rectangular_matrices() {
        let a = m(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let b = m(3, 2, &[7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
        let c = a.multiply(&b).unwrap();
        assert_eq!(c, m(2, 2, &[58.0, 64.0, 139.0, 154.0]));
    }

    #[test]
    fn mismatched_inner_dimensions_give_none() {
        let a = m(2, 3, &[0.0; 6]);
        let b = m(2, 2, &[0.0; 4]);
        assert_eq!(a.multiply(&b), None);
    }

    #[test]
    fn transpose_swaps_indices() {
        let a = m(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let t = a.transpose();
        assert_eq!(t.rows(), 3);
        assert_eq!(t.cols(), 2);
        assert_eq!(t, m(3, 2, &[1.0, 4.0, 2.0, 5.0, 3.0, 6.0]));
        assert_eq!(t.transpose(), a);
    }

    #[test]
    fn empty_matrices_multiply_to_empty() {
        let a = m(0, 0, &[]);
        assert_eq!(a.multiply(&a).unwrap().rows(), 0);
    }

    #[test]
    fn power_matches_fibonacci() {
        // [[1, 1], [1, 0]]^10 = [[F11, F10], [F10, F9]] = [[89, 55], [55, 34]].
        let fib = m(2, 2, &[1.0, 1.0, 1.0, 0.0]);
        assert_eq!(fib.pow(10).unwrap(), m(2, 2, &[89.0, 55.0, 55.0, 34.0]));
        assert_eq!(fib.pow(0).unwrap(), Matrix::identity(2));
    }

    #[test]
    fn power_rejects_non_square() {
        let a = m(2, 3, &[0.0; 6]);
        assert_eq!(a.pow(2), None);
    }
}
