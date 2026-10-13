//! Segment tree.

/// A segment tree over `T` that answers range queries with an associative `combine`.
///
/// Stored bottom-up in a flat `Vec`: the leaves sit at `n..2n` and each internal node `i`
/// holds the combination of its children `2i` and `2i + 1`.
pub struct SegmentTree<T, F> {
    n: usize,
    tree: Vec<T>,
    combine: F,
}

impl<T: Clone, F: Fn(&T, &T) -> T> SegmentTree<T, F> {
    /// Builds a tree over `values`, merging neighbouring values with `combine`.
    ///
    /// `combine` must be associative. Queries always combine values in index order, so
    /// it does not need to be commutative.
    pub fn new(values: &[T], combine: F) -> Self {
        let n = values.len();
        // The first `n` slots are placeholders for internal nodes and are overwritten below.
        let mut tree = Vec::with_capacity(2 * n);
        tree.extend(values.iter().cloned());
        tree.extend(values.iter().cloned());
        for i in (1..n).rev() {
            let merged = combine(&tree[2 * i], &tree[2 * i + 1]);
            tree[i] = merged;
        }
        Self { n, tree, combine }
    }

    /// Returns the number of values in the tree.
    pub fn len(&self) -> usize {
        self.n
    }

    /// Returns `true` if the tree holds no values.
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// Replaces the value at `index`, returning `false` if `index` is out of range.
    pub fn update(&mut self, index: usize, value: T) -> bool {
        if index >= self.n {
            return false;
        }
        let mut pos = index + self.n;
        self.tree[pos] = value;
        pos /= 2;
        while pos > 0 {
            let merged = (self.combine)(&self.tree[2 * pos], &self.tree[2 * pos + 1]);
            self.tree[pos] = merged;
            pos /= 2;
        }
        true
    }

    /// Combines the values in `start..end`, or returns `None` if the range is empty or
    /// extends past the end of the tree.
    pub fn query(&self, start: usize, end: usize) -> Option<T> {
        if start >= end || end > self.n {
            return None;
        }
        // Nodes taken from the left side come in index order, and nodes from the right
        // side come in reverse, so each side is accumulated separately and joined at the end.
        let mut left: Option<T> = None;
        let mut right: Option<T> = None;
        let mut l = start + self.n;
        let mut r = end + self.n;
        while l < r {
            if l % 2 == 1 {
                left = Some(match left {
                    None => self.tree[l].clone(),
                    Some(acc) => (self.combine)(&acc, &self.tree[l]),
                });
                l += 1;
            }
            if r % 2 == 1 {
                r -= 1;
                right = Some(match right {
                    None => self.tree[r].clone(),
                    Some(acc) => (self.combine)(&self.tree[r], &acc),
                });
            }
            l /= 2;
            r /= 2;
        }
        match (left, right) {
            (Some(a), Some(b)) => Some((self.combine)(&a, &b)),
            (a, None) => a,
            (None, b) => b,
        }
    }
}
