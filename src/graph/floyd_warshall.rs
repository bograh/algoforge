//! All-pairs shortest paths with the Floyd-Warshall algorithm.

/// Distance matrix where `None` marks an unreachable pair.
pub type Matrix = Vec<Vec<Option<i64>>>;

/// Returns the all-pairs distance matrix for a weighted directed edge list.
///
/// `result[i][j]` is the shortest distance from `i` to `j`, or `None` when
/// `j` is unreachable. Returns `None` on an out-of-range endpoint or a
/// negative cycle.
pub fn floyd_warshall(n: usize, edges: &[(usize, usize, i64)]) -> Option<Matrix> {
    run(n, edges).map(|(dist, _)| dist)
}

/// Computes distances and the first hop `next[i][j]` on each shortest path.
fn run(n: usize, edges: &[(usize, usize, i64)]) -> Option<(Matrix, Vec<Vec<Option<usize>>>)> {
    if edges.iter().any(|&(u, v, _)| u >= n || v >= n) {
        return None;
    }
    let mut dist: Matrix = vec![vec![None; n]; n];
    let mut next = vec![vec![None; n]; n];
    for (i, row) in dist.iter_mut().enumerate() {
        row[i] = Some(0);
    }
    for (i, row) in next.iter_mut().enumerate() {
        row[i] = Some(i);
    }
    for &(u, v, w) in edges {
        let better = match dist[u][v] {
            None => true,
            Some(current) => w < current,
        };
        if better {
            dist[u][v] = Some(w);
            next[u][v] = Some(v);
        }
    }
    for k in 0..n {
        for i in 0..n {
            let Some(dik) = dist[i][k] else { continue };
            for j in 0..n {
                let Some(dkj) = dist[k][j] else { continue };
                let candidate = dik.saturating_add(dkj);
                let improves = match dist[i][j] {
                    None => true,
                    Some(current) => candidate < current,
                };
                if improves {
                    dist[i][j] = Some(candidate);
                    next[i][j] = next[i][k];
                }
            }
        }
    }
    if (0..n).any(|i| matches!(dist[i][i], Some(d) if d < 0)) {
        return None;
    }
    Some((dist, next))
}
