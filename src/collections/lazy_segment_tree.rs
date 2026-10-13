//! Lazy segment tree.
//!
//! Supports adding a value to every element of a range and summing a range,
//! both in logarithmic time. Each node caches the sum of its range. An addition
//! that covers a whole node updates that cached sum and is recorded as a lazy
//! tag. Tags move down to the children only when an operation has to look
//! inside the node. A sum does not move tags at all: while descending it adds
//! each partly covered node's tag, multiplied by the overlap, to the result.
//!
//! The tree is an implicit binary tree held in two `Vec<i64>`s and indexed from
//! 1, with children `2i` and `2i + 1`. It needs 4n slots for n values.
//!
//! - Range add and range sum: O(log n)
//! - Point get: O(log n)
//! - Build from a slice: O(n)
//! - Space: O(n)

/// A segment tree over `i64` supporting range addition and range sum.
///
/// # Examples
///
/// ```
/// use algoforge::collections::lazy_segment_tree::LazySegmentTree;
///
/// let mut tree = LazySegmentTree::with_len(5);
/// assert!(tree.range_add(1, 4, 3));
/// assert!(tree.range_add(2, 5, -1));
/// assert_eq!(tree.range_sum(0, 5), Some(6));
/// assert_eq!(tree.point_get(2), Some(2));
/// ```
///
/// Node `i` caches the sum of its range. Its children are `2i` and `2i + 1`, and the
/// root is node 1. `lazy[i]` is an addition that applies to every value under `i` but
/// has not been copied into the children yet.
pub struct LazySegmentTree {
    n: usize,
    sum: Vec<i64>,
    lazy: Vec<i64>,
}

impl LazySegmentTree {
    /// Creates a tree of `n` zeros.
    pub fn with_len(n: usize) -> Self {
        Self {
            n,
            sum: vec![0; 4 * n],
            lazy: vec![0; 4 * n],
        }
    }

    /// Builds a tree holding the values of `values`, in O(n) time.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::lazy_segment_tree::LazySegmentTree;
    ///
    /// let tree = LazySegmentTree::from_slice(&[1, 2, 3, 4]);
    /// assert_eq!(tree.range_sum(1, 3), Some(5));
    /// ```
    pub fn from_slice(values: &[i64]) -> Self {
        let mut tree = Self::with_len(values.len());
        if !values.is_empty() {
            tree.build(1, 0, values.len(), values);
        }
        tree
    }

    /// Returns the number of values in the tree.
    pub fn len(&self) -> usize {
        self.n
    }

    /// Returns `true` if the tree holds no values.
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// Adds `delta` to every value in `start..end`.
    ///
    /// Returns `false` and changes nothing if the range is empty or extends past the end.
    pub fn range_add(&mut self, start: usize, end: usize, delta: i64) -> bool {
        if start >= end || end > self.n {
            return false;
        }
        self.add_rec(1, 0, self.n, start, end, delta);
        true
    }

    /// Returns the sum of the values in `start..end`, or `None` if the range is empty or
    /// extends past the end.
    pub fn range_sum(&self, start: usize, end: usize) -> Option<i64> {
        if start >= end || end > self.n {
            return None;
        }
        Some(self.sum_rec(1, 0, self.n, start, end))
    }

    /// Returns the value at `index`, or `None` if `index` is out of range.
    pub fn point_get(&self, index: usize) -> Option<i64> {
        self.range_sum(index, index.checked_add(1)?)
    }

    /// Fills the sums under `node` from the values in `lo..hi`.
    fn build(&mut self, node: usize, lo: usize, hi: usize, values: &[i64]) {
        if hi - lo == 1 {
            self.sum[node] = values[lo];
            return;
        }
        let mid = lo + (hi - lo) / 2;
        self.build(2 * node, lo, mid, values);
        self.build(2 * node + 1, mid, hi, values);
        self.sum[node] = self.sum[2 * node] + self.sum[2 * node + 1];
    }

    /// Records `delta` for all `len` values under `node`, without touching the children.
    fn apply(&mut self, node: usize, len: usize, delta: i64) {
        self.sum[node] += delta * len as i64;
        self.lazy[node] += delta;
    }

    /// Moves the pending addition at `node` down into its two children.
    fn push(&mut self, node: usize, lo: usize, hi: usize) {
        let delta = self.lazy[node];
        if delta != 0 {
            let mid = lo + (hi - lo) / 2;
            self.apply(2 * node, mid - lo, delta);
            self.apply(2 * node + 1, hi - mid, delta);
            self.lazy[node] = 0;
        }
    }

    /// Adds `delta` to the part of `node`'s range `lo..hi` that overlaps `l..r`.
    fn add_rec(&mut self, node: usize, lo: usize, hi: usize, l: usize, r: usize, delta: i64) {
        if r <= lo || hi <= l {
            return;
        }
        if l <= lo && hi <= r {
            self.apply(node, hi - lo, delta);
            return;
        }
        self.push(node, lo, hi);
        let mid = lo + (hi - lo) / 2;
        self.add_rec(2 * node, lo, mid, l, r, delta);
        self.add_rec(2 * node + 1, mid, hi, l, r, delta);
        self.sum[node] = self.sum[2 * node] + self.sum[2 * node + 1];
    }

    /// Sums the part of `node`'s range `lo..hi` that overlaps `l..r`.
    ///
    /// Pending additions are not pushed here. A partially covered node adds its own
    /// pending tag once for each overlapping position.
    fn sum_rec(&self, node: usize, lo: usize, hi: usize, l: usize, r: usize) -> i64 {
        if r <= lo || hi <= l {
            return 0;
        }
        if l <= lo && hi <= r {
            return self.sum[node];
        }
        let mid = lo + (hi - lo) / 2;
        let overlap = hi.min(r) - lo.max(l);
        self.lazy[node] * overlap as i64
            + self.sum_rec(2 * node, lo, mid, l, r)
            + self.sum_rec(2 * node + 1, mid, hi, l, r)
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

    /// Picks a random non-empty range `start..end` inside `0..n`.
    fn random_range(state: &mut u64, n: usize) -> (usize, usize) {
        let a = xorshift(state) as usize % n;
        let b = xorshift(state) as usize % n;
        (a.min(b), a.max(b) + 1)
    }

    #[test]
    fn empty_tree_rejects_every_range() {
        let mut tree = LazySegmentTree::with_len(0);
        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
        assert_eq!(tree.range_sum(0, 0), None);
        assert_eq!(tree.point_get(0), None);
        assert!(!tree.range_add(0, 1, 5));
    }

    #[test]
    fn new_tree_is_zero_filled() {
        let tree = LazySegmentTree::with_len(5);
        assert_eq!(tree.len(), 5);
        assert_eq!(tree.range_sum(0, 5), Some(0));
        assert_eq!(tree.point_get(4), Some(0));
    }

    #[test]
    fn range_add_then_sum() {
        let mut tree = LazySegmentTree::with_len(8);
        assert!(tree.range_add(0, 8, 1));
        assert_eq!(tree.range_sum(2, 6), Some(4));
        assert!(tree.range_add(3, 5, 10));
        assert_eq!(tree.range_sum(0, 8), Some(28));
        assert_eq!(tree.point_get(3), Some(11));
        assert_eq!(tree.point_get(7), Some(1));
    }

    #[test]
    fn invalid_ranges_are_rejected_without_changes() {
        let mut tree = LazySegmentTree::with_len(8);
        assert_eq!(tree.range_sum(3, 3), None);
        assert_eq!(tree.range_sum(2, 9), None);
        assert_eq!(tree.point_get(8), None);
        assert!(!tree.range_add(4, 2, 1));
        assert!(!tree.range_add(0, 9, 1));
        assert_eq!(tree.range_sum(0, 8), Some(0));
    }

    #[test]
    fn matches_plain_array_under_random_operations() {
        let n = 23;
        let mut tree = LazySegmentTree::with_len(n);
        let mut naive = vec![0i64; n];
        let mut state = 99u64;
        for _ in 0..500 {
            let (start, end) = random_range(&mut state, n);
            let delta = (xorshift(&mut state) % 201) as i64 - 100;
            assert!(tree.range_add(start, end, delta));
            for value in &mut naive[start..end] {
                *value += delta;
            }

            let (qs, qe) = random_range(&mut state, n);
            let expected: i64 = naive[qs..qe].iter().sum();
            assert_eq!(tree.range_sum(qs, qe), Some(expected));
        }
        for (i, &expected) in naive.iter().enumerate() {
            assert_eq!(tree.point_get(i), Some(expected));
        }
    }

    #[test]
    fn from_slice_matches_repeated_adds() {
        let values = [4_i64, -2, 7, 0, 3];
        let built = LazySegmentTree::from_slice(&values);
        let mut added = LazySegmentTree::with_len(values.len());
        for (i, &value) in values.iter().enumerate() {
            assert!(added.range_add(i, i + 1, value));
        }
        assert_eq!(built.len(), 5);
        assert_eq!(built.range_sum(0, 5), added.range_sum(0, 5));
        assert_eq!(built.range_sum(1, 4), Some(5));
        assert_eq!(built.point_get(2), Some(7));
    }

    #[test]
    fn from_empty_slice_is_empty() {
        let tree = LazySegmentTree::from_slice(&[]);
        assert!(tree.is_empty());
        assert_eq!(tree.range_sum(0, 0), None);
    }
}
