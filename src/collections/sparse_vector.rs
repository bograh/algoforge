//! Sparse vector.

/// A vector of `i64` values that stores only its non-zero entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SparseVector {
    dimension: usize,
    entries: Vec<(usize, i64)>,
}

impl SparseVector {
    /// Creates a vector of the given dimension whose entries are all zero.
    pub fn with_dimension(_dimension: usize) -> Self {
        todo!()
    }

    /// Returns the dimension of the vector, including its zero entries.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the dimension is zero.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Returns the number of non-zero entries.
    pub fn nnz(&self) -> usize {
        todo!()
    }

    /// Returns the value at `index`, or `None` if `index` is out of range.
    pub fn get(&self, _index: usize) -> Option<i64> {
        todo!()
    }

    /// Sets the value at `index`. Setting zero removes the entry.
    ///
    /// Returns `false`, and changes nothing, if `index` is out of range.
    pub fn set(&mut self, _index: usize, _value: i64) -> bool {
        todo!()
    }

    /// Returns the element-wise sum, or `None` if the dimensions differ or a sum overflows.
    pub fn add(&self, _other: &Self) -> Option<Self> {
        todo!()
    }

    /// Returns the dot product, or `None` if the dimensions differ or the result overflows.
    pub fn dot(&self, _other: &Self) -> Option<i64> {
        todo!()
    }

    /// Iterates over the non-zero entries as `(index, &value)`, in index order.
    pub fn iter(&self) -> impl Iterator<Item = (usize, &i64)> + '_ {
        // `todo!()` cannot stand in for an `impl Iterator` return type.
        std::iter::empty()
    }
}
