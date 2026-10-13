//! Disjoint-set union (union find).

/// A disjoint-set forest over the indices `0..len()`.
pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl UnionFind {
    /// Creates an empty structure with no elements.
    pub fn new() -> Self {
        todo!()
    }

    /// Creates a structure with `n` singleton sets, indexed `0..n`.
    pub fn with_len(_n: usize) -> Self {
        todo!()
    }

    /// Adds a new singleton set and returns its index.
    pub fn push(&mut self) -> usize {
        todo!()
    }

    /// Returns the representative of the set containing `x`, or `None` if `x` is out of range.
    pub fn find(&mut self, _x: usize) -> Option<usize> {
        todo!()
    }

    /// Merges the sets containing `a` and `b`.
    ///
    /// Returns `Some(true)` if two sets were merged, `Some(false)` if they were already
    /// the same set, and `None` if either index is out of range.
    pub fn union(&mut self, _a: usize, _b: usize) -> Option<bool> {
        todo!()
    }

    /// Returns `Some(true)` if `a` and `b` are in the same set, or `None` if either index
    /// is out of range.
    pub fn connected(&mut self, _a: usize, _b: usize) -> Option<bool> {
        todo!()
    }

    /// Returns the number of disjoint sets.
    pub fn component_count(&self) -> usize {
        todo!()
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if there are no elements.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

impl Default for UnionFind {
    fn default() -> Self {
        Self::new()
    }
}
