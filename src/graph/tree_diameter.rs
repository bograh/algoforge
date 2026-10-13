//! Diameter of an unweighted tree.

use std::collections::VecDeque;

/// Returns the length in edges of the longest path in a tree, together with
/// the vertices of one such path in order.
///
/// Returns `None` if `adj` is empty, is not a tree, or contains an out-of-range
/// neighbour index.
pub fn tree_diameter(adj: &[Vec<usize>]) -> Option<(usize, Vec<usize>)> {
    let n = adj.len();
    if n == 0 || adj.iter().flatten().any(|&v| v >= n) {
        return None;
    }
    // Each undirected edge is listed twice, so a tree has 2(n - 1) entries.
    if adj.iter().map(Vec::len).sum::<usize>() != 2 * (n - 1) {
        return None;
    }

    let (first, _) = bfs(adj, 0);
    if first.contains(&usize::MAX) {
        return None;
    }
    // The farthest vertex from any start is an endpoint of a diameter.
    let a = farthest(&first);
    let (dist, parent) = bfs(adj, a);
    let b = farthest(&dist);

    let mut path = vec![b];
    let mut v = b;
    while v != a {
        v = parent[v];
        path.push(v);
    }
    path.reverse();
    Some((dist[b], path))
}

/// BFS distances and parents from `src`; unreachable vertices keep `usize::MAX`.
fn bfs(adj: &[Vec<usize>], src: usize) -> (Vec<usize>, Vec<usize>) {
    let n = adj.len();
    let mut dist = vec![usize::MAX; n];
    let mut parent = vec![usize::MAX; n];
    dist[src] = 0;
    let mut queue = VecDeque::from([src]);
    while let Some(u) = queue.pop_front() {
        for &v in &adj[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                parent[v] = u;
                queue.push_back(v);
            }
        }
    }
    (dist, parent)
}

/// Index of the largest finite distance.
fn farthest(dist: &[usize]) -> usize {
    (0..dist.len()).max_by_key(|&i| dist[i]).unwrap_or(0)
}
