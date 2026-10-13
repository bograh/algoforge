//! Diameter of an unweighted tree.

/// Returns the length in edges of the longest path in a tree, together with
/// the vertices of one such path in order.
///
/// Returns `None` if `adj` is empty, is not a tree, or contains an out-of-range
/// neighbour index.
pub fn tree_diameter(_adj: &[Vec<usize>]) -> Option<(usize, Vec<usize>)> {
    todo!()
}
