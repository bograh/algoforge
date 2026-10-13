//! Fenwick tree (binary indexed tree).

/// A binary indexed tree over `i64` supporting point additions and prefix sums.
///
/// Slot `i` (1-based) holds the sum of the `lowbit(i)` values that end at position `i`.
pub struct FenwickTree {
    tree: Vec<i64>,
}

impl FenwickTree {
    /// Creates a tree of `n` zeros.
    pub fn with_len(n: usize) -> Self {
        Self {
            tree: vec![0; n + 1],
        }
    }

    /// Returns the number of values in the tree.
    pub fn len(&self) -> usize {
        self.tree.len() - 1
    }

    /// Returns `true` if the tree holds no values.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Adds `delta` to the value at `index`, returning `false` if `index` is out of range.
    pub fn add(&mut self, index: usize, delta: i64) -> bool {
        if index >= self.len() {
            return false;
        }
        let mut i = index + 1;
        while i < self.tree.len() {
            self.tree[i] += delta;
            i += lowbit(i);
        }
        true
    }

    /// Returns the sum of the values at indices `0..end`, or `None` if `end` is out of range.
    pub fn prefix_sum(&self, end: usize) -> Option<i64> {
        if end > self.len() {
            return None;
        }
        let mut i = end;
        let mut total = 0;
        while i > 0 {
            total += self.tree[i];
            i -= lowbit(i);
        }
        Some(total)
    }

    /// Returns the sum of the values at indices `start..end`, or `None` if the range is
    /// reversed or extends past the end.
    pub fn range_sum(&self, start: usize, end: usize) -> Option<i64> {
        if start > end {
            return None;
        }
        Some(self.prefix_sum(end)? - self.prefix_sum(start)?)
    }
}

/// Returns the lowest set bit of `i`, which is the number of values slot `i` covers.
fn lowbit(i: usize) -> usize {
    i & i.wrapping_neg()
}
