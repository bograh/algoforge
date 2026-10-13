//! Lowest common ancestor queries on a rooted tree by binary lifting.

/// Precomputed ancestor table for answering LCA queries on a fixed tree.
pub struct Lca;

impl Lca {
    /// Builds the structure for the tree `adj` rooted at `root`.
    ///
    /// Returns `None` if `adj` is not a tree on `0..adj.len()` or `root` is out
    /// of range.
    pub fn new(_adj: &[Vec<usize>], _root: usize) -> Option<Self> {
        todo!()
    }

    /// Depth of `u` (the root has depth 0), or `None` if `u` is out of range.
    pub fn depth(&self, _u: usize) -> Option<usize> {
        todo!()
    }

    /// The ancestor `k` steps above `u`, or `None` if it does not exist.
    pub fn kth_ancestor(&self, _u: usize, _k: usize) -> Option<usize> {
        todo!()
    }

    /// The lowest common ancestor of `u` and `v`, or `None` if either is out
    /// of range.
    pub fn lca(&self, _u: usize, _v: usize) -> Option<usize> {
        todo!()
    }
}
