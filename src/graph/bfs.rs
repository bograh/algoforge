//! Breadth-first search.

use std::collections::VecDeque;

/// Returns the BFS visiting order starting from `source`.
///
/// Vertices unreachable from `source` are omitted. An out-of-range source
/// yields an empty order.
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
}
