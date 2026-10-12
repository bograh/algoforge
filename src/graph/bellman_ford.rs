//! Single-source shortest paths with Bellman-Ford.

/// Returns shortest distances from `source` over a weighted edge list.
///
/// Edges are `(from, to, weight)` and may be negative. Returns `None` if
/// `source` or an edge endpoint is out of range, or if a negative cycle is
/// reachable from `source`.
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
}
