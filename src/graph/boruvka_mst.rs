//! Minimum spanning tree with Borůvka's algorithm.

/// Total weight and edges `(u, v, weight)` of a spanning tree or forest.
pub type Mst = (u64, Vec<(usize, usize, u64)>);

/// Returns a minimum spanning tree over `n` vertices from an undirected edge list.
///
/// Returns `None` if the graph is disconnected or an endpoint is out of range.
pub fn boruvka_mst(_n: usize, _edges: &[(usize, usize, u64)]) -> Option<Mst> {
    todo!()
}
