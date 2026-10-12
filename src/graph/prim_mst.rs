//! Minimum spanning tree with Prim's algorithm.

/// Total weight and edges `(from, to, weight)` of a spanning tree or forest.
pub type Mst = (u64, Vec<(usize, usize, u64)>);

/// Returns the total weight and tree edges `(from, to, weight)` of a minimum
/// spanning tree.
///
/// `adj` must be symmetric: every undirected edge appears in both lists.
/// Returns `None` if the graph is disconnected or contains an invalid index.
pub fn prim_mst(_adj: &[Vec<(usize, u64)>]) -> Option<Mst> {
    todo!()
}
