//! Strongly connected components with Tarjan's algorithm.

/// Returns the strongly connected components of a directed graph.
///
/// Each component is a list of vertices. Components are returned in reverse
/// topological order of the condensation: a component appears before every
/// component that can reach it.
pub fn tarjan_scc(_adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    todo!()
}
