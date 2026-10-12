//! Single-source shortest paths with the Bellman-Ford algorithm.
//!
//! Relaxes every edge repeatedly. After `V - 1` passes all shortest paths
//! (which use at most `V - 1` edges) are final. One extra pass that still
//! improves a distance proves a reachable negative cycle. Unlike Dijkstra,
//! negative weights are fine.
//!
//! - Time: O(V * E)
//! - Space: O(V)

/// Returns shortest distances from `source` over a weighted edge list.
///
/// Edges are `(from, to, weight)` and may be negative. Returns `None` if
/// `source` or an edge endpoint is out of range, or if a negative cycle is
/// reachable from `source`.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bellman_ford::bellman_ford;
///
/// let edges = [(0, 1, 4), (0, 2, 5), (2, 1, -3)];
/// assert_eq!(bellman_ford(3, &edges, 0), Some(vec![Some(0), Some(2), Some(5)]));
/// assert_eq!(bellman_ford(2, &[(0, 1, -1), (1, 0, -1)], 0), None);
/// ```
pub fn bellman_ford(
    n: usize,
    edges: &[(usize, usize, i64)],
    source: usize,
) -> Option<Vec<Option<i64>>> {
    if source >= n || !in_range(n, edges) {
        return None;
    }
    let mut dist = vec![None; n];
    dist[source] = Some(0);
    converge(n, edges, &mut dist).then_some(dist)
}

/// Returns `true` when every endpoint is a valid vertex index.
fn in_range(n: usize, edges: &[(usize, usize, i64)]) -> bool {
    edges.iter().all(|&(u, v, _)| u < n && v < n)
}

/// One relaxation pass over all edges. Returns `true` if any distance changed.
fn relax_all(edges: &[(usize, usize, i64)], dist: &mut [Option<i64>]) -> bool {
    let mut changed = false;
    for &(u, v, w) in edges {
        let Some(du) = dist[u] else { continue };
        let candidate = du.saturating_add(w);
        let improves = match dist[v] {
            None => true,
            Some(dv) => candidate < dv,
        };
        if improves {
            dist[v] = Some(candidate);
            changed = true;
        }
    }
    changed
}

/// Runs `n - 1` relaxation passes, then checks for a negative cycle.
///
/// Returns `true` when the distances are stable, `false` on a negative cycle.
fn converge(n: usize, edges: &[(usize, usize, i64)], dist: &mut [Option<i64>]) -> bool {
    for _ in 1..n {
        if !relax_all(edges, dist) {
            return true;
        }
    }
    !relax_all(edges, dist)
}

/// Computes feasible potentials: distances from an implicit source joined to
/// every vertex with weight zero.
///
/// Every vertex starts at distance `0`, so negative cycles are detected
/// anywhere in the graph, not only those reachable from one source. Returns
/// `None` on a negative cycle or an out-of-range endpoint. For every edge
/// `(u, v, w)` the result satisfies `potential[v] <= potential[u] + w`, which
/// is the property Johnson's algorithm relies on.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bellman_ford::bellman_ford_all;
///
/// let edges = [(0, 1, 2), (1, 2, -4)];
/// assert_eq!(bellman_ford_all(3, &edges), Some(vec![0, 0, -4]));
/// ```
pub fn bellman_ford_all(n: usize, edges: &[(usize, usize, i64)]) -> Option<Vec<i64>> {
    if !in_range(n, edges) {
        return None;
    }
    let mut dist = vec![Some(0); n];
    if !converge(n, edges, &mut dist) {
        return None;
    }
    Some(dist.into_iter().map(|d| d.unwrap_or(0)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_negative_edges_without_cycles() {
        // 0 -> 1 (4), 0 -> 2 (5), 2 -> 1 (-3): the detour through 2 is cheaper.
        let edges = [(0, 1, 4), (0, 2, 5), (2, 1, -3)];
        let dist = bellman_ford(3, &edges, 0).unwrap();
        assert_eq!(dist, vec![Some(0), Some(2), Some(5)]);
    }

    #[test]
    fn unreachable_vertices_are_none() {
        let edges = [(0, 1, 1)];
        let dist = bellman_ford(3, &edges, 0).unwrap();
        assert_eq!(dist, vec![Some(0), Some(1), None]);
    }

    #[test]
    fn detects_reachable_negative_cycle() {
        let edges = [(0, 1, 1), (1, 2, -2), (2, 1, 0)];
        assert_eq!(bellman_ford(3, &edges, 0), None);
    }

    #[test]
    fn ignores_negative_cycle_it_cannot_reach() {
        let edges = [(0, 1, 2), (2, 3, -1), (3, 2, -1)];
        let dist = bellman_ford(4, &edges, 0).unwrap();
        assert_eq!(dist[1], Some(2));
        assert_eq!(dist[2], None);
    }

    #[test]
    fn invalid_input_returns_none() {
        assert_eq!(bellman_ford(2, &[], 5), None);
        assert_eq!(bellman_ford(2, &[(0, 2, 1)], 0), None);
    }

    #[test]
    fn potentials_satisfy_every_edge() {
        let edges = [(0, 1, 2), (1, 2, -4), (0, 2, 1), (2, 0, 3)];
        let pot = bellman_ford_all(3, &edges).unwrap();
        for &(u, v, w) in &edges {
            assert!(pot[v] <= pot[u] + w);
        }
    }

    #[test]
    fn potentials_detect_isolated_negative_cycles() {
        let edges = [(0, 1, 1), (2, 3, -1), (3, 2, -1)];
        assert_eq!(bellman_ford_all(4, &edges), None);
    }

    #[test]
    fn potentials_of_edgeless_graph_are_zero() {
        assert_eq!(bellman_ford_all(3, &[]), Some(vec![0, 0, 0]));
    }
}
