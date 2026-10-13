//! Maximum flow with the Edmonds-Karp algorithm.

/// Returns the maximum flow from `source` to `sink` in a directed network.
///
/// `edges` are `(from, to, capacity)`. Returns `None` for out-of-range
/// vertices or if the total flow overflows `u64`.
pub fn max_flow(
    _n: usize,
    _edges: &[(usize, usize, u64)],
    _source: usize,
    _sink: usize,
) -> Option<u64> {
    todo!()
}
