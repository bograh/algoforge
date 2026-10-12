//! All-pairs shortest paths with Johnson's algorithm.
//!
//! Makes weights non-negative so Dijkstra's algorithm can run from every
//! vertex. One Bellman-Ford pass from a virtual source yields potentials `h`;
//! the reweighted edge `w + h[u] - h[v]` is never negative. Shortest paths are
//! preserved, and each true distance is recovered as `d' - h[s] + h[t]`.
//! Negative cycles are detected by the Bellman-Ford step.
//!
//! - Time: O(V * E log V), better than Floyd-Warshall on sparse graphs
//! - Space: O(V^2) for the output matrix

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Distance matrix where `None` marks an unreachable pair.
pub type Matrix = Vec<Vec<Option<i64>>>;

/// Returns all-pairs shortest distances for a sparse weighted digraph.
///
/// Returns `None` on an out-of-range endpoint or a negative cycle.
///
/// # Examples
///
/// ```
/// use algoforge::graph::johnson::johnson;
///
/// let edges = [(0, 1, 3), (1, 2, -2), (0, 2, 4)];
/// let m = johnson(3, &edges).unwrap();
/// assert_eq!(m[0], vec![Some(0), Some(3), Some(1)]);
/// assert_eq!(johnson(2, &[(0, 1, 1), (1, 0, -2)]), None);
/// ```
pub fn johnson(n: usize, edges: &[(usize, usize, i64)]) -> Option<Matrix> {
    if edges.iter().any(|&(u, v, _)| u >= n || v >= n) {
        return None;
    }
    let h = potentials(n, edges)?;
    let adj = reweight(n, edges, &h)?;
    let mut matrix = Vec::with_capacity(n);
    for source in 0..n {
        matrix.push(row_from(&adj, &h, source)?);
    }
    Some(matrix)
}

/// Bellman-Ford from a virtual source joined to every vertex with weight 0.
///
/// Returns feasible potentials `h` with `h[v] <= h[u] + w` for every edge.
fn potentials(n: usize, edges: &[(usize, usize, i64)]) -> Option<Vec<i64>> {
    let mut h = vec![0i64; n];
    for _ in 0..=n {
        let mut changed = false;
        for &(u, v, w) in edges {
            let candidate = h[u].saturating_add(w);
            if candidate < h[v] {
                h[v] = candidate;
                changed = true;
            }
        }
        if !changed {
            return Some(h);
        }
    }
    None
}

/// Shifts each weight to `w + h[u] - h[v]`, which is never negative.
fn reweight(n: usize, edges: &[(usize, usize, i64)], h: &[i64]) -> Option<Vec<Vec<(usize, u64)>>> {
    let mut adj = vec![Vec::new(); n];
    for &(u, v, w) in edges {
        let shifted = w.checked_add(h[u])?.checked_sub(h[v])?;
        adj[u].push((v, u64::try_from(shifted).ok()?));
    }
    Some(adj)
}

/// Dijkstra on reweighted edges, mapped back to true distances from `source`.
fn row_from(adj: &[Vec<(usize, u64)>], h: &[i64], source: usize) -> Option<Vec<Option<i64>>> {
    let n = adj.len();
    let mut dist: Vec<Option<u64>> = vec![None; n];
    dist[source] = Some(0);
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0u64, source)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if matches!(dist[u], Some(best) if d > best) {
            continue;
        }
        for &(v, w) in &adj[u] {
            let candidate = d.saturating_add(w);
            match dist[v] {
                Some(current) if current <= candidate => {}
                _ => {
                    dist[v] = Some(candidate);
                    heap.push(Reverse((candidate, v)));
                }
            }
        }
    }
    dist.iter()
        .enumerate()
        .map(|(v, d)| {
            let d = *d;
            match d {
                None => Some(None),
                Some(d) => {
                    let shifted = i64::try_from(d).ok()?;
                    Some(Some(shifted.checked_sub(h[source])?.checked_add(h[v])?))
                }
            }
        })
        .collect()
}

/// Returns the shortest distances from one `source` to every vertex.
///
/// Runs Bellman-Ford once and a single Dijkstra, so it is cheaper than the
/// full matrix when only one row is needed.
///
/// # Examples
///
/// ```
/// use algoforge::graph::johnson::johnson_row;
///
/// let edges = [(0, 1, 3), (1, 2, -2), (0, 2, 4)];
/// assert_eq!(johnson_row(3, &edges, 1), Some(vec![None, Some(0), Some(-2)]));
/// ```
pub fn johnson_row(
    n: usize,
    edges: &[(usize, usize, i64)],
    source: usize,
) -> Option<Vec<Option<i64>>> {
    if source >= n || edges.iter().any(|&(u, v, _)| u >= n || v >= n) {
        return None;
    }
    let h = potentials(n, edges)?;
    let adj = reweight(n, edges, &h)?;
    row_from(&adj, &h, source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_hand_computed_matrix_with_negative_edges() {
        let edges = [(0, 1, 3), (1, 2, -2), (0, 2, 4)];
        let m = johnson(3, &edges).unwrap();
        assert_eq!(m[0], vec![Some(0), Some(3), Some(1)]);
        assert_eq!(m[1], vec![None, Some(0), Some(-2)]);
        assert_eq!(m[2], vec![None, None, Some(0)]);
    }

    #[test]
    fn unreachable_pairs_are_none() {
        let m = johnson(3, &[(0, 1, 5)]).unwrap();
        assert_eq!(m[2][0], None);
        assert_eq!(m[0][2], None);
    }

    #[test]
    fn detects_negative_cycles() {
        assert_eq!(johnson(2, &[(0, 1, 1), (1, 0, -2)]), None);
    }

    #[test]
    fn rejects_out_of_range_endpoints() {
        assert_eq!(johnson(2, &[(0, 7, 1)]), None);
    }

    #[test]
    fn empty_graph_gives_empty_matrix() {
        assert_eq!(johnson(0, &[]), Some(vec![]));
    }

    #[test]
    fn single_row_matches_full_matrix() {
        let edges = [(0, 1, 3), (1, 2, -2), (0, 2, 4), (2, 0, 1)];
        let full = johnson(3, &edges).unwrap();
        for (s, row) in full.iter().enumerate() {
            assert_eq!(johnson_row(3, &edges, s).as_ref(), Some(row));
        }
    }

    #[test]
    fn single_row_rejects_bad_source() {
        assert_eq!(johnson_row(2, &[(0, 1, 1)], 5), None);
    }
}
