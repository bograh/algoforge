//! Depth-first search.

/// Returns vertices reachable from `source` in DFS preorder.
///
/// An out-of-range source yields an empty order.
pub fn dfs_preorder(adj: &[Vec<usize>], source: usize) -> Vec<usize> {
    traverse(adj, source).0
}

/// Returns vertices reachable from `source` in DFS postorder.
///
/// A vertex appears only after all vertices discovered through it.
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
