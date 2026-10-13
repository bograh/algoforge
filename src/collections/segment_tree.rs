//! Segment tree.

/// A segment tree over `T` that answers range queries with an associative `combine`.
pub struct SegmentTree<T, F> {
    n: usize,
    tree: Vec<T>,
    combine: F,
}

impl<T: Clone, F: Fn(&T, &T) -> T> SegmentTree<T, F> {
    /// Builds a tree over `values`, merging neighbouring values with `combine`.
    pub fn new(_values: &[T], _combine: F) -> Self {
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

    /// Replaces the value at `index`, returning `false` if `index` is out of range.
    pub fn update(&mut self, _index: usize, _value: T) -> bool {
        todo!()
    }

    /// Combines the values in `start..end`, or returns `None` if the range is empty or
    /// extends past the end of the tree.
    pub fn query(&self, _start: usize, _end: usize) -> Option<T> {
        todo!()
    }
}
