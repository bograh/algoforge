//! Disjoint-set union (union find).
//!
//! A disjoint-set forest stores each set as a tree whose root is the set's
//! representative. `find` walks up to the root and, on the way, points every
//! visited node at its grandparent (path halving), which flattens the trees for
//! later calls. `union` attaches the root of the smaller tree under the root of
//! the larger one (union by size), which keeps the trees shallow.
//!
//! - `find`, `union` and `connected`: O(alpha(n)) amortised, where alpha is the
//!   inverse Ackermann function and is at most 4 for any realistic input
//! - `component_count`, `len` and `is_empty`: O(1)
//! - Space: O(n)

/// A disjoint-set forest over the indices `0..len()`.
///
/// # Examples
///
/// ```
/// use algoforge::collections::union_find::UnionFind;
///
/// let mut sets = UnionFind::with_len(4);
/// sets.union(0, 1);
/// sets.union(2, 3);
/// assert_eq!(sets.component_count(), 2);
/// assert_eq!(sets.connected(0, 1), Some(true));
/// assert_eq!(sets.connected(1, 2), Some(false));
/// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::union_find::UnionFind;
    ///
    /// let mut sets = UnionFind::with_len(3);
    /// assert_eq!(sets.union(0, 2), Some(true));
    /// assert_eq!(sets.union(2, 0), Some(false));
    /// assert_eq!(sets.union(0, 5), None);
    /// ```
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

    /// Returns the number of elements in the set containing `x`, or `None` if `x` is out of range.
    pub fn component_size(&mut self, x: usize) -> Option<usize> {
        let root = self.find(x)?;
        Some(self.size[root])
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic pseudo-random values, so the randomised test is repeatable.
    fn xorshift(state: &mut u64) -> u64 {
        let mut x = *state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *state = x;
        x
    }

    #[test]
    fn empty_structure() {
        let mut uf = UnionFind::new();
        assert!(uf.is_empty());
        assert_eq!(uf.len(), 0);
        assert_eq!(uf.component_count(), 0);
        assert_eq!(uf.find(0), None);
        assert_eq!(uf.union(0, 1), None);
    }

    #[test]
    fn push_adds_singletons() {
        let mut uf = UnionFind::default();
        assert_eq!(uf.push(), 0);
        assert_eq!(uf.push(), 1);
        assert_eq!(uf.push(), 2);
        assert_eq!(uf.len(), 3);
        assert_eq!(uf.component_count(), 3);
        assert_eq!(uf.connected(0, 1), Some(false));
        assert_eq!(uf.connected(2, 2), Some(true));
    }

    #[test]
    fn union_is_idempotent() {
        let mut uf = UnionFind::with_len(4);
        assert_eq!(uf.union(0, 1), Some(true));
        assert_eq!(uf.union(1, 0), Some(false));
        assert_eq!(uf.union(2, 2), Some(false));
        assert_eq!(uf.component_count(), 3);
        assert_eq!(uf.connected(0, 1), Some(true));
    }

    #[test]
    fn connectivity_is_transitive() {
        let mut uf = UnionFind::with_len(5);
        uf.union(0, 1);
        uf.union(1, 2);
        uf.union(3, 4);
        assert_eq!(uf.connected(0, 2), Some(true));
        assert_eq!(uf.connected(0, 3), Some(false));
        assert_eq!(uf.component_count(), 2);
    }

    #[test]
    fn out_of_range_indices_return_none() {
        let mut uf = UnionFind::with_len(3);
        assert_eq!(uf.find(3), None);
        assert_eq!(uf.union(0, 9), None);
        assert_eq!(uf.connected(9, 0), None);
        assert_eq!(uf.component_count(), 3);
    }

    #[test]
    fn matches_naive_labelling() {
        let n = 40;
        let mut uf = UnionFind::with_len(n);
        let mut label: Vec<usize> = (0..n).collect();
        let mut state = 42u64;
        for _ in 0..200 {
            let a = xorshift(&mut state) as usize % n;
            let b = xorshift(&mut state) as usize % n;
            let expected_merge = label[a] != label[b];
            let (old, new) = (label[b], label[a]);
            for entry in label.iter_mut() {
                if *entry == old {
                    *entry = new;
                }
            }
            assert_eq!(uf.union(a, b), Some(expected_merge));
        }
        for (i, &li) in label.iter().enumerate() {
            for (j, &lj) in label.iter().enumerate() {
                assert_eq!(uf.connected(i, j), Some(li == lj));
            }
        }
        let mut distinct = label.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(uf.component_count(), distinct.len());
    }
}

#[cfg(test)]
mod size_tests {
    use super::*;

    #[test]
    fn component_size_counts_members() {
        let mut uf = UnionFind::with_len(5);
        uf.union(0, 1);
        uf.union(2, 3);
        uf.union(1, 2);
        assert_eq!(uf.component_size(3), Some(4));
        assert_eq!(uf.component_size(4), Some(1));
        assert_eq!(uf.component_size(7), None);
    }

    #[test]
    fn component_size_follows_merges_of_equal_sets() {
        let mut uf = UnionFind::with_len(4);
        uf.union(0, 1);
        uf.union(0, 1);
        assert_eq!(uf.component_size(1), Some(2));
        assert_eq!(uf.component_size(2), Some(1));
    }
}
