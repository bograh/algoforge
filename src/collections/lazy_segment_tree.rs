//! Lazy segment tree.

/// A segment tree over `i64` supporting range addition and range sum.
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
