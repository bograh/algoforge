//! Shortest Path Faster Algorithm (SPFA) for single-source shortest paths.

/// Reasons why [`spfa`] cannot produce distances.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpfaError {
    /// The source vertex is not part of the graph.
    SourceOutOfRange,
    /// A negative-weight cycle is reachable from the source.
    NegativeCycle,
}

/// Computes shortest distances from `source` in a directed graph with signed
/// weights, given as `(to, weight)` adjacency lists.
///
/// Unreachable vertices get `None`.
pub fn spfa(_adj: &[Vec<(usize, i64)>], _source: usize) -> Result<Vec<Option<i64>>, SpfaError> {
    todo!()
}
