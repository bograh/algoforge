//! Disjoint-set union (union find).

/// A disjoint-set forest over the indices `0..len()`.
pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl UnionFind {
    /// Creates an empty structure with no elements.
    pub fn new() -> Self {
        Self {
            parent: Vec::new(),
            size: Vec::new(),
            components: 0,
        }
    }

    /// Creates a structure with `n` singleton sets, indexed `0..n`.
    pub fn with_len(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            components: n,
        }
    }

    /// Adds a new singleton set and returns its index.
    pub fn push(&mut self) -> usize {
        let idx = self.parent.len();
        self.parent.push(idx);
        self.size.push(1);
        self.components += 1;
        idx
    }

    /// Returns the representative of the set containing `x`, or `None` if `x` is out of range.
    pub fn find(&mut self, x: usize) -> Option<usize> {
        if x >= self.parent.len() {
            return None;
        }
        let mut current = x;
        // Path halving: each visited node points to its grandparent.
        while self.parent[current] != current {
            let grandparent = self.parent[self.parent[current]];
            self.parent[current] = grandparent;
            current = grandparent;
        }
        Some(current)
    }

    /// Merges the sets containing `a` and `b`.
    ///
    /// Returns `Some(true)` if two sets were merged, `Some(false)` if they were already
    /// the same set, and `None` if either index is out of range.
    pub fn union(&mut self, a: usize, b: usize) -> Option<bool> {
        let root_a = self.find(a)?;
        let root_b = self.find(b)?;
        if root_a == root_b {
            return Some(false);
        }
        let (big, small) = if self.size[root_a] >= self.size[root_b] {
            (root_a, root_b)
        } else {
            (root_b, root_a)
        };
        self.parent[small] = big;
        self.size[big] += self.size[small];
        self.components -= 1;
        Some(true)
    }

    /// Returns `Some(true)` if `a` and `b` are in the same set, or `None` if either index
    /// is out of range.
    pub fn connected(&mut self, a: usize, b: usize) -> Option<bool> {
        let root_a = self.find(a)?;
        let root_b = self.find(b)?;
        Some(root_a == root_b)
    }

    /// Returns the number of disjoint sets.
    pub fn component_count(&self) -> usize {
        self.components
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        self.parent.len()
    }

    /// Returns `true` if there are no elements.
    pub fn is_empty(&self) -> bool {
        self.parent.is_empty()
    }
}

impl Default for UnionFind {
    fn default() -> Self {
        Self::new()
    }
}
