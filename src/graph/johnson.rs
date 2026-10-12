//! All-pairs shortest paths with Johnson's algorithm.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Distance matrix where `None` marks an unreachable pair.
pub type Matrix = Vec<Vec<Option<i64>>>;

/// Returns all-pairs shortest distances for a sparse weighted digraph.
///
/// Returns `None` on an out-of-range endpoint or a negative cycle.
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
