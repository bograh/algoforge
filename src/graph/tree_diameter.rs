//! Diameter of an unweighted tree.
//!
//! The diameter is the longest shortest path between any two vertices. It is
//! found with two breadth-first searches. The first BFS from any vertex ends
//! at a vertex `a` that is an endpoint of some diameter. A second BFS from `a`
//! finds the farthest vertex `b`, and the path from `b` back to `a` through the
//! BFS parents is a diameter path.
//!
//! - Time: O(n), since each BFS visits every vertex and edge once
//! - Space: O(n) for the distance and parent arrays
//! - Input: an adjacency list for a tree. Each edge appears in both lists.

use std::collections::VecDeque;

/// Returns the length in edges of the longest path in a tree, together with
/// the vertices of one such path in order.
///
/// Returns `None` if `adj` is empty, is not a tree, or contains an out-of-range
/// neighbour index.
///
/// # Examples
///
/// ```
/// use algoforge::graph::tree_diameter::tree_diameter;
///
/// // A path 0 - 1 - 2 - 3 has diameter 3.
/// let adj = vec![vec![1], vec![0, 2], vec![1, 3], vec![2]];
/// let (len, path) = tree_diameter(&adj).unwrap();
/// assert_eq!(len, 3);
/// assert_eq!(path.len(), 4);
/// ```
pub fn tree_diameter(adj: &[Vec<usize>]) -> Option<(usize, Vec<usize>)> {
    let (a, b, len, parent) = diameter_ends(adj)?;

    let mut path = vec![b];
    let mut v = b;
    while v != a {
        v = parent[v];
        path.push(v);
    }
    path.reverse();
    Some((len, path))
}

/// Length in edges of the longest path in a tree, without building the path.
///
/// Returns `None` under the same conditions as [`tree_diameter`].
///
/// # Examples
///
/// ```
/// use algoforge::graph::tree_diameter::tree_diameter_length;
///
/// // A star with three leaves has diameter 2.
/// let adj = vec![vec![1, 2, 3], vec![0], vec![0], vec![0]];
/// assert_eq!(tree_diameter_length(&adj), Some(2));
/// ```
pub fn tree_diameter_length(adj: &[Vec<usize>]) -> Option<usize> {
    diameter_ends(adj).map(|(_, _, len, _)| len)
}

/// Finds the two endpoints `a` and `b` of a diameter, its length, and the BFS
/// parent array rooted at `a`.
fn diameter_ends(adj: &[Vec<usize>]) -> Option<(usize, usize, usize, Vec<usize>)> {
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
    Some((a, b, dist[b], parent))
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference answer: the largest BFS distance over all start vertices.
    fn brute_force_diameter(adj: &[Vec<usize>]) -> usize {
        (0..adj.len())
            .map(|s| {
                let (dist, _) = bfs(adj, s);
                dist.into_iter().max().unwrap_or(0)
            })
            .max()
            .unwrap_or(0)
    }

    fn assert_valid_path(adj: &[Vec<usize>], path: &[usize]) {
        for pair in path.windows(2) {
            assert!(adj[pair[0]].contains(&pair[1]), "{pair:?} is not an edge");
        }
    }

    #[test]
    fn single_vertex_has_zero_diameter() {
        assert_eq!(tree_diameter(&[vec![]]), Some((0, vec![0])));
    }

    #[test]
    fn path_diameter_spans_whole_path() {
        let adj = vec![vec![1], vec![0, 2], vec![1, 3], vec![2, 4], vec![3]];
        let (len, path) = tree_diameter(&adj).unwrap();
        assert_eq!(len, 4);
        assert_eq!(path.len(), 5);
        assert_valid_path(&adj, &path);
        let (first, last) = (path[0], path[4]);
        assert!(first == 0 && last == 4 || first == 4 && last == 0);
    }

    #[test]
    fn star_has_diameter_two() {
        let adj = vec![vec![1, 2, 3, 4], vec![0], vec![0], vec![0], vec![0]];
        let (len, path) = tree_diameter(&adj).unwrap();
        assert_eq!(len, 2);
        assert_eq!(path.len(), 3);
        assert_valid_path(&adj, &path);
        assert_eq!(path[1], 0);
    }

    #[test]
    fn rejects_empty_forest_and_cycles() {
        assert_eq!(tree_diameter(&[]), None);
        // Two separate edges: not connected.
        assert_eq!(tree_diameter(&[vec![1], vec![0], vec![3], vec![2]]), None);
        // A triangle: too many edges for a tree.
        assert_eq!(tree_diameter(&[vec![1, 2], vec![0, 2], vec![0, 1]]), None);
    }

    #[test]
    fn matches_brute_force_on_pseudo_random_trees() {
        // Fixed-seed LCG: vertex i attaches to a random earlier vertex.
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = move |bound: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((state >> 33) as usize) % bound
        };
        for n in 2..=40 {
            let mut adj = vec![Vec::new(); n];
            for v in 1..n {
                let p = next(v);
                adj[v].push(p);
                adj[p].push(v);
            }
            let (len, path) = tree_diameter(&adj).unwrap();
            assert_eq!(len, brute_force_diameter(&adj), "n = {n}");
            assert_eq!(path.len(), len + 1);
            assert_valid_path(&adj, &path);
        }
    }

    #[test]
    fn length_query_agrees_with_full_diameter() {
        let adj = vec![vec![1], vec![0, 2], vec![1, 3], vec![2, 4], vec![3]];
        assert_eq!(tree_diameter_length(&adj), Some(4));
        assert_eq!(tree_diameter_length(&[]), None);
        assert_eq!(tree_diameter_length(&[vec![1], vec![]]), None);
    }
}
