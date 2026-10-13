//! Shortest Path Faster Algorithm (SPFA) for single-source shortest paths.
//!
//! SPFA is a queue-based variant of Bellman-Ford. A vertex is queued when its
//! distance drops, and only queued vertices are relaxed. On typical graphs this
//! is much faster than relaxing every edge in each round. Negative edges are
//! allowed. A negative cycle is detected when a vertex's best walk reaches
//! `n` edges, since a shortest walk on `n` vertices has at most `n - 1` edges.
//!
//! - Time: O(n * m) worst case, usually close to O(m) on sparse graphs
//! - Space: O(n + m) for the distance, predecessor and queue state
//! - Graph: directed, `(to, weight)` adjacency lists, weights in `i64`
//!
//! Distances use `i64`, so weight sums must stay within that range.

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
///
/// # Examples
///
/// ```
/// use algoforge::graph::spfa::spfa;
///
/// // 0 -> 2 -> 1 (cost 2 - 1) beats the direct edge 0 -> 1 (cost 4).
/// let adj = vec![
///     vec![(1, 4), (2, 2)],
///     vec![(3, 3)],
///     vec![(1, -1)],
///     vec![],
/// ];
/// assert_eq!(spfa(&adj, 0), Ok(vec![Some(0), Some(1), Some(2), Some(4)]));
/// ```
pub fn spfa(adj: &[Vec<(usize, i64)>], source: usize) -> Result<Vec<Option<i64>>, SpfaError> {
    let (dist, _) = run(adj, source)?;
    Ok(dist)
}

/// Shortest path from `source` to `target` as `(total weight, vertices)`.
///
/// Returns `Ok(None)` when `target` is unreachable. The vertex list starts at
/// `source` and ends at `target`.
///
/// # Examples
///
/// ```
/// use algoforge::graph::spfa::shortest_path;
///
/// let adj = vec![vec![(1, 2)], vec![(2, 2)], vec![]];
/// assert_eq!(shortest_path(&adj, 0, 2), Ok(Some((4, vec![0, 1, 2]))));
/// ```
pub fn shortest_path(
    adj: &[Vec<(usize, i64)>],
    source: usize,
    target: usize,
) -> Result<Option<(i64, Vec<usize>)>, SpfaError> {
    let (dist, pred) = run(adj, source)?;
    let Some(total) = dist.get(target).copied().flatten() else {
        return Ok(None);
    };
    let mut path = vec![target];
    let mut v = target;
    while let Some(p) = pred[v] {
        path.push(p);
        v = p;
    }
    path.reverse();
    Ok(Some((total, path)))
}

/// Distances and predecessors produced by the SPFA loop.
type Run = (Vec<Option<i64>>, Vec<Option<usize>>);

/// Core SPFA loop. Returns distances and each vertex's predecessor on its best walk.
fn run(adj: &[Vec<(usize, i64)>], source: usize) -> Result<Run, SpfaError> {
    let n = adj.len();
    if source >= n {
        return Err(SpfaError::SourceOutOfRange);
    }

    let mut dist: Vec<Option<i64>> = vec![None; n];
    let mut pred: Vec<Option<usize>> = vec![None; n];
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
            pred[v] = Some(u);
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
    Ok((dist, pred))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plain Bellman-Ford, used as the reference on graphs without cycles.
    fn bellman_ford(adj: &[Vec<(usize, i64)>], source: usize) -> Vec<Option<i64>> {
        let n = adj.len();
        let mut dist = vec![None; n];
        dist[source] = Some(0);
        for _ in 1..n {
            for (u, edges) in adj.iter().enumerate() {
                let Some(du) = dist[u] else {
                    continue;
                };
                for &(v, w) in edges {
                    let better = match dist[v] {
                        None => true,
                        Some(old) => du + w < old,
                    };
                    if better {
                        dist[v] = Some(du + w);
                    }
                }
            }
        }
        dist
    }

    #[test]
    fn negative_edges_without_cycles() {
        let adj = vec![vec![(1, 4), (2, 5)], vec![(3, 2)], vec![(1, -3)], vec![]];
        assert_eq!(spfa(&adj, 0), Ok(vec![Some(0), Some(2), Some(5), Some(4)]));
    }

    #[test]
    fn unreachable_vertices_have_no_distance() {
        let adj = vec![vec![(1, 7)], vec![], vec![(0, 1)]];
        assert_eq!(spfa(&adj, 0), Ok(vec![Some(0), Some(7), None]));
    }

    #[test]
    fn detects_reachable_negative_cycle() {
        let adj = vec![vec![(1, 1)], vec![(2, -2)], vec![(1, -1)]];
        assert_eq!(spfa(&adj, 0), Err(SpfaError::NegativeCycle));
    }

    #[test]
    fn ignores_negative_cycles_that_are_unreachable() {
        let adj = vec![vec![(1, 1)], vec![], vec![(3, -1)], vec![(2, -1)]];
        assert_eq!(spfa(&adj, 0), Ok(vec![Some(0), Some(1), None, None]));
    }

    #[test]
    fn rejects_source_out_of_range() {
        assert_eq!(spfa(&[vec![]], 1), Err(SpfaError::SourceOutOfRange));
        assert_eq!(spfa(&[], 0), Err(SpfaError::SourceOutOfRange));
    }

    #[test]
    fn matches_bellman_ford_on_pseudo_random_dags() {
        // Edges only go from lower to higher index, so there are no cycles and
        // negative weights are safe. The LCG has a fixed seed.
        let mut state: u64 = 0x5851_f42d_4c95_7f2d;
        let mut next = move |bound: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % bound
        };
        for n in 2..=12 {
            let mut adj = vec![Vec::new(); n];
            for (u, row) in adj.iter_mut().enumerate() {
                for v in (u + 1)..n {
                    if next(3) == 0 {
                        let w = next(16) as i64 - 5;
                        row.push((v, w));
                    }
                }
            }
            let source = next(n as u64) as usize;
            assert_eq!(
                spfa(&adj, source),
                Ok(bellman_ford(&adj, source)),
                "n = {n}"
            );
        }
    }

    #[test]
    fn shortest_path_reconstructs_the_route() {
        let adj = vec![vec![(1, 4), (2, 5)], vec![(3, 2)], vec![(1, -3)], vec![]];
        assert_eq!(shortest_path(&adj, 0, 3), Ok(Some((4, vec![0, 2, 1, 3]))));
        assert_eq!(shortest_path(&adj, 0, 0), Ok(Some((0, vec![0]))));
        assert_eq!(shortest_path(&adj, 3, 0), Ok(None));
    }
}
