//! Fenwick tree (binary indexed tree).
//!
//! A Fenwick tree stores prefix sums so that both point updates and prefix
//! queries take logarithmic time. Slot `i` (1-based) holds the sum of the
//! `lowbit(i)` values ending at position `i`, where `lowbit(i) = i & -i` is the
//! largest power of two dividing `i`. Repeatedly subtracting `lowbit` from a
//! prefix length visits the disjoint slots that make up that prefix, and
//! repeatedly adding `lowbit` to a position visits every slot whose block
//! contains it, which is what an update has to fix.
//!
//! - Point add: O(log n)
//! - Prefix sum and range sum: O(log n)
//! - Build from a slice: O(n)
//! - Space: O(n)

/// A binary indexed tree over `i64` supporting point additions and prefix sums.
///
/// Slot `i` (1-based) holds the sum of the `lowbit(i)` values that end at position `i`.
///
/// # Examples
///
/// ```
/// use algoforge::collections::fenwick_tree::FenwickTree;
///
/// let mut counts = FenwickTree::with_len(5);
/// counts.add(0, 2);
/// counts.add(3, 5);
/// assert_eq!(counts.prefix_sum(4), Some(7));
/// assert_eq!(counts.range_sum(1, 4), Some(5));
/// ```
pub struct FenwickTree {
    tree: Vec<i64>,
}

impl FenwickTree {
    /// Builds a tree whose values are `values`, in O(n) time.
    pub fn from_slice(values: &[i64]) -> Self {
        let n = values.len();
        let mut tree: Vec<i64> = vec![0; n + 1];
        tree[1..].copy_from_slice(values);
        // Pushing each finished slot into its parent gives every slot its full sum.
        let mut i = 1;
        while i <= n {
            let parent = i + lowbit(i);
            if parent <= n {
                let value = tree[i];
                tree[parent] += value;
            }
            i += 1;
        }
        Self { tree }
    }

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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::fenwick_tree::FenwickTree;
    ///
    /// let mut tree = FenwickTree::with_len(3);
    /// assert!(tree.add(1, 4));
    /// assert!(!tree.add(3, 1));
    /// assert_eq!(tree.range_sum(0, 3), Some(4));
    /// ```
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
    fn empty_tree_has_only_the_empty_prefix() {
        let mut tree = FenwickTree::with_len(0);
        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
        assert_eq!(tree.prefix_sum(0), Some(0));
        assert_eq!(tree.prefix_sum(1), None);
        assert_eq!(tree.range_sum(0, 0), Some(0));
        assert!(!tree.add(0, 1));
    }

    #[test]
    fn prefix_sums_of_increasing_values() {
        let mut tree = FenwickTree::with_len(8);
        for i in 0..8 {
            assert!(tree.add(i, i as i64 + 1));
        }
        assert_eq!(tree.prefix_sum(0), Some(0));
        assert_eq!(tree.prefix_sum(3), Some(6));
        assert_eq!(tree.prefix_sum(8), Some(36));
    }

    #[test]
    fn range_sums_use_prefix_differences() {
        let mut tree = FenwickTree::with_len(8);
        for i in 0..8 {
            tree.add(i, i as i64 + 1);
        }
        assert_eq!(tree.range_sum(2, 5), Some(12));
        assert_eq!(tree.range_sum(4, 4), Some(0));
        assert_eq!(tree.range_sum(5, 2), None);
        assert_eq!(tree.range_sum(0, 9), None);
    }

    #[test]
    fn negative_deltas_reduce_the_sums() {
        let mut tree = FenwickTree::with_len(4);
        tree.add(1, 10);
        tree.add(1, -4);
        tree.add(3, -1);
        assert_eq!(tree.range_sum(0, 4), Some(5));
        assert_eq!(tree.range_sum(1, 2), Some(6));
        assert_eq!(tree.range_sum(2, 3), Some(0));
    }

    #[test]
    fn out_of_range_add_changes_nothing() {
        let mut tree = FenwickTree::with_len(3);
        assert!(!tree.add(3, 1));
        assert_eq!(tree.prefix_sum(4), None);
        assert_eq!(tree.range_sum(0, 3), Some(0));
    }

    #[test]
    fn matches_plain_array_under_random_updates() {
        let n = 37;
        let mut tree = FenwickTree::with_len(n);
        let mut naive = vec![0i64; n];
        let mut state = 2024u64;
        for _ in 0..500 {
            let index = xorshift(&mut state) as usize % n;
            let delta = (xorshift(&mut state) % 201) as i64 - 100;
            assert!(tree.add(index, delta));
            naive[index] += delta;

            let a = xorshift(&mut state) as usize % (n + 1);
            let b = xorshift(&mut state) as usize % (n + 1);
            let (start, end) = (a.min(b), a.max(b));
            let expected: i64 = naive[start..end].iter().sum();
            assert_eq!(tree.range_sum(start, end), Some(expected));
        }
    }

    #[test]
    fn from_slice_matches_incremental_adds() {
        let values: Vec<i64> = (0..37).map(|i| (i * 7 % 13) - 6).collect();
        let built = FenwickTree::from_slice(&values);
        let mut added = FenwickTree::with_len(values.len());
        for (i, &value) in values.iter().enumerate() {
            assert!(added.add(i, value));
        }
        assert_eq!(built.len(), values.len());
        for end in 0..=values.len() {
            assert_eq!(built.prefix_sum(end), added.prefix_sum(end));
        }
    }

    #[test]
    fn from_empty_slice_is_empty() {
        let tree = FenwickTree::from_slice(&[]);
        assert!(tree.is_empty());
        assert_eq!(tree.prefix_sum(0), Some(0));
    }
}
