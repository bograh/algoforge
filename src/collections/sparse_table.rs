//! Static range-minimum queries with a sparse table.

use std::ops::Range;

/// Answers range-minimum queries over a fixed slice of values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SparseTable<T> {
    levels: Vec<Vec<T>>,
}

impl<T: Ord + Clone> SparseTable<T> {
    /// Builds a table over a copy of `values`.
    pub fn new(_values: &[T]) -> Self {
        todo!()
    }

    /// Returns the smallest value in `range`, or `None` if the range is empty
    /// or extends past the end of the table.
    pub fn query(&self, _range: Range<usize>) -> Option<&T> {
        todo!()
    }

    /// Returns the number of values the table was built from.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the table was built from no values.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
