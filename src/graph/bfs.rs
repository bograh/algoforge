//! Breadth-first search.
//!
//! Explores a graph level by level from a source vertex using a FIFO queue.
//! Every edge has unit weight, so the first time a vertex is discovered its
//! distance is the length of a shortest path. The same traversal also yields a
//! shortest path with the fewest edges via parent pointers.
//!
//! - Time: O(V + E)
//! - Space: O(V)

use std::collections::VecDeque;

/// Returns the BFS visiting order starting from `source`.
///
/// Vertices unreachable from `source` are omitted. An out-of-range source
/// yields an empty order.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bfs::bfs_order;
///
/// let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
/// assert_eq!(bfs_order(&adj, 0), vec![0, 1, 2, 3]);
/// ```
pub fn bfs_order(adj: &[Vec<usize>], source: usize) -> Vec<usize> {
    if source >= adj.len() {
        return Vec::new();
    }
    let mut seen = vec![false; adj.len()];
    let mut order = Vec::new();
    let mut queue = VecDeque::new();
    seen[source] = true;
    queue.push_back(source);
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            if !seen[v] {
                seen[v] = true;
                queue.push_back(v);
            }
        }
    }
    order
}

/// Returns the number of edges on a shortest path from `source` to each vertex.
///
/// Unreachable vertices are `None`.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bfs::bfs_distances;
///
/// let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
/// let dist = bfs_distances(&adj, 0);
/// assert_eq!(dist, vec![Some(0), Some(1), Some(1), Some(2)]);
/// ```
pub fn bfs_distances(adj: &[Vec<usize>], source: usize) -> Vec<Option<usize>> {
    let mut dist = vec![None; adj.len()];
    if source >= adj.len() {
        return dist;
    }
    dist[source] = Some(0);
    let mut queue = VecDeque::from([source]);
    while let Some(u) = queue.pop_front() {
        let Some(du) = dist[u] else { continue };
        for &v in &adj[u] {
            if dist[v].is_none() {
                dist[v] = Some(du + 1);
                queue.push_back(v);
            }
        }
    }
    dist
}

/// Returns a path with the fewest edges from `source` to `target`, including both ends.
///
/// Returns `None` if either vertex is out of range or `target` is unreachable.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bfs::shortest_path;
///
/// let adj = vec![vec![1], vec![2], vec![]];
/// assert_eq!(shortest_path(&adj, 0, 2), Some(vec![0, 1, 2]));
/// assert_eq!(shortest_path(&adj, 2, 0), None);
/// ```
pub fn shortest_path(adj: &[Vec<usize>], source: usize, target: usize) -> Option<Vec<usize>> {
    if source >= adj.len() || target >= adj.len() {
        return None;
    }
    let mut parent = vec![None; adj.len()];
    let mut seen = vec![false; adj.len()];
    seen[source] = true;
    let mut queue = VecDeque::from([source]);
    while let Some(u) = queue.pop_front() {
        if u == target {
            break;
        }
        for &v in &adj[u] {
            if !seen[v] {
                seen[v] = true;
                parent[v] = Some(u);
                queue.push_back(v);
            }
        }
    }
    if !seen[target] {
        return None;
    }
    let mut path = vec![target];
    let mut cur = target;
    while let Some(p) = parent[cur] {
        path.push(p);
        cur = p;
    }
    path.reverse();
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Vec<usize>> {
        // 0 -> 1 -> 3, 0 -> 2 -> 3, 3 -> 4, and 5 is isolated.
        vec![vec![1, 2], vec![3], vec![3], vec![4], vec![], vec![]]
    }

    #[test]
    fn visits_in_level_order() {
        assert_eq!(bfs_order(&sample(), 0), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn computes_distances() {
        let dist = bfs_distances(&sample(), 0);
        assert_eq!(dist[0], Some(0));
        assert_eq!(dist[3], Some(2));
        assert_eq!(dist[4], Some(3));
    }

    #[test]
    fn unreachable_vertices_are_skipped() {
        assert_eq!(bfs_order(&sample(), 1), vec![1, 3, 4]);
        assert_eq!(bfs_distances(&sample(), 1)[0], None);
        assert_eq!(bfs_distances(&sample(), 0)[5], None);
    }

    #[test]
    fn out_of_range_source_is_empty() {
        assert!(bfs_order(&sample(), 99).is_empty());
        assert!(bfs_distances(&sample(), 99).iter().all(Option::is_none));
    }

    #[test]
    fn single_vertex_graph() {
        assert_eq!(bfs_order(&[vec![]], 0), vec![0]);
    }

    #[test]
    fn shortest_path_uses_fewest_edges() {
        // Direct edge 0 -> 3 must win over the two-hop route 0 -> 1 -> 3.
        let adj = vec![vec![1, 3], vec![2], vec![3], vec![]];
        assert_eq!(shortest_path(&adj, 0, 3), Some(vec![0, 3]));
    }

    #[test]
    fn shortest_path_reports_unreachable() {
        let adj = vec![vec![1], vec![], vec![]];
        assert_eq!(shortest_path(&adj, 0, 2), None);
        assert_eq!(shortest_path(&adj, 0, 7), None);
    }

    #[test]
    fn shortest_path_to_self() {
        let adj = vec![vec![1], vec![0]];
        assert_eq!(shortest_path(&adj, 1, 1), Some(vec![1]));
    }
}
