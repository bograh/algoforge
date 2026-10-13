//! Centroid decomposition of a tree.

/// Splits a tree recursively at its centroids and returns, for each vertex,
/// its parent in the resulting centroid tree. The root of the centroid tree
/// has parent `None`.
///
/// Returns `None` if `adj` is empty, is not a tree, or contains an out-of-range
/// neighbour index.
pub fn centroid_decomposition(_adj: &[Vec<usize>]) -> Option<Vec<Option<usize>>> {
    todo!()
}
