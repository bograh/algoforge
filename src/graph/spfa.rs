//! Shortest Path Faster Algorithm (SPFA) for single-source shortest paths.

use std::collections::VecDeque;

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
pub fn spfa(adj: &[Vec<(usize, i64)>], source: usize) -> Result<Vec<Option<i64>>, SpfaError> {
    let n = adj.len();
    if source >= n {
        return Err(SpfaError::SourceOutOfRange);
    }

    let mut dist: Vec<Option<i64>> = vec![None; n];
    let mut in_queue = vec![false; n];
    // Number of edges on the walk that produced each distance. A shortest walk
    // has fewer than n edges, so reaching n proves a negative cycle.
    let mut edges = vec![0usize; n];
    let mut queue = VecDeque::new();

    dist[source] = Some(0);
    queue.push_back(source);
    in_queue[source] = true;

    while let Some(u) = queue.pop_front() {
        in_queue[u] = false;
        let Some(du) = dist[u] else {
            continue;
        };
        for &(v, w) in &adj[u] {
            let candidate = du + w;
            let improves = match dist[v] {
                None => true,
                Some(old) => candidate < old,
            };
            if !improves {
                continue;
            }
            dist[v] = Some(candidate);
            edges[v] = edges[u] + 1;
            if edges[v] >= n {
                return Err(SpfaError::NegativeCycle);
            }
            if !in_queue[v] {
                in_queue[v] = true;
                queue.push_back(v);
            }
        }
    }
    Ok(dist)
}
