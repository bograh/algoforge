//! Depth-first search.
//!
//! Explores as far as possible along each branch before backtracking. The
//! implementation uses an explicit stack of `(vertex, next neighbour)` pairs
//! instead of recursion, so very deep graphs cannot overflow the call stack.
//! Preorder records a vertex when it is discovered; postorder records it once
//! all of its descendants are finished.
//!
//! - Time: O(V + E)
//! - Space: O(V) for the visited set and the stack

/// Returns vertices reachable from `source` in DFS preorder.
///
/// An out-of-range source yields an empty order.
///
/// # Examples
///
/// ```
/// use algoforge::graph::dfs::dfs_preorder;
///
/// let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
/// assert_eq!(dfs_preorder(&adj, 0), vec![0, 1, 3, 2]);
/// ```
pub fn dfs_preorder(adj: &[Vec<usize>], source: usize) -> Vec<usize> {
    traverse(adj, source).0
}

/// Returns vertices reachable from `source` in DFS postorder.
///
/// A vertex appears only after all vertices discovered through it.
///
/// # Examples
///
/// ```
/// use algoforge::graph::dfs::dfs_postorder;
///
/// let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
/// assert_eq!(dfs_postorder(&adj, 0), vec![3, 1, 2, 0]);
/// ```
pub fn dfs_postorder(adj: &[Vec<usize>], source: usize) -> Vec<usize> {
    traverse(adj, source).1
}

/// Iterative DFS returning `(preorder, postorder)`.
///
/// The explicit stack stores `(vertex, next neighbour index)`, which visits
/// neighbours in the same order a recursive implementation would.
fn traverse(adj: &[Vec<usize>], source: usize) -> (Vec<usize>, Vec<usize>) {
    let mut pre = Vec::new();
    let mut post = Vec::new();
    if source >= adj.len() {
        return (pre, post);
    }
    let mut seen = vec![false; adj.len()];
    let mut stack = vec![(source, 0usize)];
    seen[source] = true;
    pre.push(source);
    while let Some((u, i)) = stack.pop() {
        if let Some(&v) = adj[u].get(i) {
            stack.push((u, i + 1));
            if !seen[v] {
                seen[v] = true;
                pre.push(v);
                stack.push((v, 0));
            }
        } else {
            post.push(u);
        }
    }
    (pre, post)
}

/// Returns the postorder of a whole graph, starting a new DFS from every
/// unvisited vertex in index order.
///
/// Each vertex appears exactly once. This is the building block used by
/// strongly connected component algorithms.
///
/// # Examples
///
/// ```
/// use algoforge::graph::dfs::postorder_all;
///
/// let adj = vec![vec![1], vec![], vec![0]];
/// assert_eq!(postorder_all(&adj), vec![1, 0, 2]);
/// ```
pub fn postorder_all(adj: &[Vec<usize>]) -> Vec<usize> {
    let mut seen = vec![false; adj.len()];
    let mut post = Vec::with_capacity(adj.len());
    for root in 0..adj.len() {
        if !seen[root] {
            explore(adj, root, &mut seen, &mut post);
        }
    }
    post
}

/// Marks everything reachable from `root` as seen, appending postorder to `post`.
fn explore(adj: &[Vec<usize>], root: usize, seen: &mut [bool], post: &mut Vec<usize>) {
    seen[root] = true;
    let mut stack = vec![(root, 0usize)];
    while let Some((u, i)) = stack.pop() {
        if let Some(&v) = adj[u].get(i) {
            stack.push((u, i + 1));
            if !seen[v] {
                seen[v] = true;
                stack.push((v, 0));
            }
        } else {
            post.push(u);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Vec<usize>> {
        // 0 -> {1, 2}, 1 -> {3}, 2 -> {3}, 3 -> {}, 4 isolated.
        vec![vec![1, 2], vec![3], vec![3], vec![], vec![]]
    }

    #[test]
    fn preorder_follows_first_neighbour_first() {
        assert_eq!(dfs_preorder(&sample(), 0), vec![0, 1, 3, 2]);
    }

    #[test]
    fn postorder_finishes_children_first() {
        assert_eq!(dfs_postorder(&sample(), 0), vec![3, 1, 2, 0]);
    }

    #[test]
    fn only_reachable_vertices_are_returned() {
        assert_eq!(dfs_preorder(&sample(), 2), vec![2, 3]);
        assert_eq!(dfs_postorder(&sample(), 4), vec![4]);
    }

    #[test]
    fn handles_cycles_without_looping() {
        let adj = vec![vec![1], vec![2], vec![0]];
        assert_eq!(dfs_preorder(&adj, 0), vec![0, 1, 2]);
        assert_eq!(dfs_postorder(&adj, 0), vec![2, 1, 0]);
    }

    #[test]
    fn out_of_range_source_is_empty() {
        assert!(dfs_preorder(&sample(), 10).is_empty());
        assert!(dfs_postorder(&sample(), 10).is_empty());
    }

    #[test]
    fn postorder_all_covers_every_vertex_once() {
        let adj = vec![vec![1], vec![], vec![0], vec![]];
        let post = postorder_all(&adj);
        assert_eq!(post, vec![1, 0, 2, 3]);
        let mut sorted = post.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, vec![0, 1, 2, 3]);
    }

    #[test]
    fn postorder_all_of_empty_graph() {
        assert!(postorder_all(&[]).is_empty());
    }
}
