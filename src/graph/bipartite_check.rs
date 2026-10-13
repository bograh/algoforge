//! Bipartite checking by two-colouring.

/// Returns a two-colouring of an undirected graph, or `None` if the graph is
/// not bipartite.
///
/// `adj` must be symmetric. Each colour is `false` or `true`, and each edge
/// joins vertices of different colours. Returns `None` for out-of-range
/// neighbours too.
pub fn two_colour(_adj: &[Vec<usize>]) -> Option<Vec<bool>> {
    todo!()
}
