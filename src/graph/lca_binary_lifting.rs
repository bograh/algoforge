//! Lowest common ancestor queries on a rooted tree by binary lifting.
//!
//! The tree is rooted once. For every node `v` and every power of two `2^k`,
//! the table stores the `2^k`-th ancestor of `v`, computed from the previous
//! level as `up[k][v] = up[k - 1][up[k - 1][v]]`. A query first lifts the
//! deeper node to the depth of the other, then lifts both nodes together while
//! their ancestors differ. The last step is the parent of the node reached.
//!
//! - Preprocessing: O(n log n) time and space
//! - Query (`lca`, `kth_ancestor`, `distance`): O(log n) time
//! - The input must be a tree listed in both directions, such as `[[1], [0]]`.

use std::collections::VecDeque;

/// Precomputed ancestor table for answering LCA queries on a fixed tree.
///
/// # Examples
///
/// ```
/// use algoforge::graph::lca_binary_lifting::Lca;
///
/// // 0 is the root; 1 and 2 are its children; 3 hangs below 1.
/// let adj = vec![vec![1, 2], vec![0, 3], vec![0], vec![1]];
/// let tree = Lca::new(&adj, 0).unwrap();
/// assert_eq!(tree.lca(3, 2), Some(0));
/// assert_eq!(tree.kth_ancestor(3, 1), Some(1));
/// assert_eq!(tree.distance(3, 2), Some(3));
/// ```
pub struct Lca {
    depth: Vec<usize>,
    /// `up[k][v]` is the 2^k-th ancestor of `v`; the root is its own parent.
    up: Vec<Vec<usize>>,
}

impl Lca {
    /// Builds the structure for the tree `adj` rooted at `root`.
    ///
    /// Returns `None` if `adj` is not a tree on `0..adj.len()` or `root` is out
    /// of range.
    pub fn new(adj: &[Vec<usize>], root: usize) -> Option<Self> {
        let n = adj.len();
        if root >= n || adj.iter().flatten().any(|&v| v >= n) {
            return None;
        }
        // Each undirected edge is listed twice, so a tree has 2(n - 1) entries.
        let entries: usize = adj.iter().map(Vec::len).sum();
        if entries != 2 * (n - 1) {
            return None;
        }

        let mut parent = vec![root; n];
        let mut depth = vec![usize::MAX; n];
        let mut seen = 1;
        depth[root] = 0;
        let mut queue = VecDeque::from([root]);
        while let Some(u) = queue.pop_front() {
            for &v in &adj[u] {
                if depth[v] == usize::MAX {
                    depth[v] = depth[u] + 1;
                    parent[v] = u;
                    seen += 1;
                    queue.push_back(v);
                }
            }
        }
        if seen != n {
            return None;
        }

        let levels = (usize::BITS - n.leading_zeros()).max(1) as usize;
        let mut up = vec![parent];
        for k in 1..levels {
            let prev = &up[k - 1];
            let next: Vec<usize> = (0..n).map(|v| prev[prev[v]]).collect();
            up.push(next);
        }
        Some(Lca { depth, up })
    }

    /// Depth of `u` (the root has depth 0), or `None` if `u` is out of range.
    pub fn depth(&self, u: usize) -> Option<usize> {
        self.depth.get(u).copied()
    }

    /// The ancestor `k` steps above `u`, or `None` if it does not exist.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::graph::lca_binary_lifting::Lca;
    ///
    /// let adj = vec![vec![1], vec![0, 2], vec![1]];
    /// let tree = Lca::new(&adj, 0).unwrap();
    /// assert_eq!(tree.kth_ancestor(2, 2), Some(0));
    /// assert_eq!(tree.kth_ancestor(2, 3), None);
    /// ```
    pub fn kth_ancestor(&self, u: usize, k: usize) -> Option<usize> {
        if k > self.depth(u)? {
            return None;
        }
        let mut v = u;
        for (i, level) in self.up.iter().enumerate() {
            if (k >> i) & 1 == 1 {
                v = level[v];
            }
        }
        Some(v)
    }

    /// The lowest common ancestor of `u` and `v`, or `None` if either is out
    /// of range.
    pub fn lca(&self, u: usize, v: usize) -> Option<usize> {
        let (mut a, mut b) = (u, v);
        let (da, db) = (self.depth(a)?, self.depth(b)?);
        if da < db {
            b = self.kth_ancestor(b, db - da)?;
        } else {
            a = self.kth_ancestor(a, da - db)?;
        }
        if a == b {
            return Some(a);
        }
        for level in self.up.iter().rev() {
            if level[a] != level[b] {
                a = level[a];
                b = level[b];
            }
        }
        Some(self.up[0][a])
    }

    /// Number of edges on the path between `u` and `v`, or `None` if either is
    /// out of range.
    pub fn distance(&self, u: usize, v: usize) -> Option<usize> {
        let w = self.lca(u, v)?;
        Some(self.depth[u] + self.depth[v] - 2 * self.depth[w])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tree used by most tests:
    ///
    /// ```text
    ///         0
    ///        / \
    ///       1   2
    ///      / \   \
    ///     3   4   5
    ///             |
    ///             6
    /// ```
    fn sample_tree() -> Vec<Vec<usize>> {
        vec![
            vec![1, 2],
            vec![0, 3, 4],
            vec![0, 5],
            vec![1],
            vec![1],
            vec![2, 6],
            vec![5],
        ]
    }

    #[test]
    fn computes_depths_from_root() {
        let t = Lca::new(&sample_tree(), 0).unwrap();
        assert_eq!(t.depth(0), Some(0));
        assert_eq!(t.depth(4), Some(2));
        assert_eq!(t.depth(6), Some(3));
        assert_eq!(t.depth(7), None);
    }

    #[test]
    fn lca_of_sibling_and_cousin_pairs() {
        let t = Lca::new(&sample_tree(), 0).unwrap();
        assert_eq!(t.lca(3, 4), Some(1));
        assert_eq!(t.lca(3, 6), Some(0));
        assert_eq!(t.lca(6, 5), Some(5));
        assert_eq!(t.lca(2, 2), Some(2));
    }

    #[test]
    fn lca_is_symmetric_and_handles_ancestors() {
        let t = Lca::new(&sample_tree(), 0).unwrap();
        assert_eq!(t.lca(6, 1), t.lca(1, 6));
        assert_eq!(t.lca(6, 1), Some(0));
        assert_eq!(t.lca(0, 6), Some(0));
    }

    #[test]
    fn kth_ancestor_walks_upwards() {
        let t = Lca::new(&sample_tree(), 0).unwrap();
        assert_eq!(t.kth_ancestor(6, 0), Some(6));
        assert_eq!(t.kth_ancestor(6, 2), Some(2));
        assert_eq!(t.kth_ancestor(6, 3), Some(0));
        assert_eq!(t.kth_ancestor(6, 4), None);
    }

    #[test]
    fn rejects_non_trees_and_bad_roots() {
        // A triangle is not a tree.
        let cycle = vec![vec![1, 2], vec![0, 2], vec![0, 1]];
        assert!(Lca::new(&cycle, 0).is_none());
        // Two components.
        let split = vec![vec![1], vec![0], vec![3], vec![2]];
        assert!(Lca::new(&split, 0).is_none());
        assert!(Lca::new(&sample_tree(), 9).is_none());
    }

    #[test]
    fn distance_counts_edges_between_nodes() {
        let t = Lca::new(&sample_tree(), 0).unwrap();
        assert_eq!(t.distance(3, 4), Some(2));
        assert_eq!(t.distance(6, 0), Some(3));
        assert_eq!(t.distance(6, 6), Some(0));
        assert_eq!(t.distance(6, 9), None);
    }
}
