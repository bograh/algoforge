//! Lowest common ancestor queries on a rooted tree by binary lifting.

use std::collections::VecDeque;

/// Precomputed ancestor table for answering LCA queries on a fixed tree.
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
}
