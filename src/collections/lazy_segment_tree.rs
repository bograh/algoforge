//! Lazy segment tree.

/// A segment tree over `i64` supporting range addition and range sum.
pub struct LazySegmentTree {
    n: usize,
    sum: Vec<i64>,
    lazy: Vec<i64>,
}

impl LazySegmentTree {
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

    /// Adds `delta` to every value in `start..end`.
    ///
    /// Returns `false` and changes nothing if the range is empty or extends past the end.
    pub fn range_add(&mut self, _start: usize, _end: usize, _delta: i64) -> bool {
        todo!()
    }

    /// Returns the sum of the values in `start..end`, or `None` if the range is empty or
    /// extends past the end.
    pub fn range_sum(&self, _start: usize, _end: usize) -> Option<i64> {
        todo!()
    }

    /// Returns the value at `index`, or `None` if `index` is out of range.
    pub fn point_get(&self, _index: usize) -> Option<i64> {
        todo!()
    }
}
