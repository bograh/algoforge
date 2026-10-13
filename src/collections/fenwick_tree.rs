//! Fenwick tree (binary indexed tree).

/// A binary indexed tree over `i64` supporting point additions and prefix sums.
pub struct FenwickTree {
    tree: Vec<i64>,
}

impl FenwickTree {
    /// Creates a tree of `n` zeros.
    pub fn with_len(_n: usize) -> Self {
        todo!()
    }

    /// Returns the number of values in the tree.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the tree holds no values.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Adds `delta` to the value at `index`, returning `false` if `index` is out of range.
    pub fn add(&mut self, _index: usize, _delta: i64) -> bool {
        todo!()
    }

    /// Returns the sum of the values at indices `0..end`, or `None` if `end` is out of range.
    pub fn prefix_sum(&self, _end: usize) -> Option<i64> {
        todo!()
    }

    /// Returns the sum of the values at indices `start..end`, or `None` if the range is
    /// reversed or extends past the end.
    pub fn range_sum(&self, _start: usize, _end: usize) -> Option<i64> {
        todo!()
    }
}
