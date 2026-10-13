//! Segment tree.
//!
//! A segment tree answers range queries over a sequence in logarithmic time by
//! keeping the combination of every aligned block of values. The tree is stored
//! in a flat `Vec` in bottom-up layout: the leaves occupy `n..2n` and node `i`
//! covers its children `2i` and `2i + 1`. A query walks up from both ends of the
//! range, taking at most two nodes per level, and an update rewrites the path
//! from one leaf up to the root.
//!
//! The combine function must be associative. It does not need to be commutative,
//! because query results keep the left-to-right order of the input.
//!
//! - Build: O(n)
//! - Point update: O(log n)
//! - Range query: O(log n)
//! - Space: O(n)

/// A segment tree over `T` that answers range queries with an associative `combine`.
///
/// # Examples
///
/// ```
/// use algoforge::collections::segment_tree::SegmentTree;
///
/// let mut tree = SegmentTree::new(&[5, 2, 8, 1], |a: &i32, b: &i32| (*a).min(*b));
/// assert_eq!(tree.query(0, 3), Some(2));
/// tree.update(1, 9);
/// assert_eq!(tree.query(0, 3), Some(5));
/// assert_eq!(tree.query(2, 2), None);
/// ```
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

    /// Returns a reference to the value at `index`, or `None` if `index` is out of range.
    pub fn get(&self, index: usize) -> Option<&T> {
        if index < self.n {
            self.tree.get(self.n + index)
        } else {
            None
        }
    }

    /// Combines every value in the tree, or returns `None` if the tree is empty.
    pub fn query_all(&self) -> Option<T> {
        self.query(0, self.n)
    }

    /// Combines the values in `start..end`, or returns `None` if the range is empty or
    /// extends past the end of the tree.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::segment_tree::SegmentTree;
    ///
    /// let tree = SegmentTree::new(&[1, 2, 3, 4], |a: &i32, b: &i32| a + b);
    /// assert_eq!(tree.query(1, 4), Some(9));
    /// assert_eq!(tree.query(4, 4), None);
    /// ```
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

#[cfg(test)]
mod tests {
    use super::*;

    fn add(a: &i64, b: &i64) -> i64 {
        a + b
    }

    fn minimum(a: &i64, b: &i64) -> i64 {
        (*a).min(*b)
    }

    fn concat(a: &String, b: &String) -> String {
        format!("{a}{b}")
    }

    #[test]
    fn empty_tree_has_no_ranges() {
        let empty: Vec<i64> = Vec::new();
        let mut tree = SegmentTree::new(&empty, add);
        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
        assert_eq!(tree.query(0, 0), None);
        assert_eq!(tree.query(0, 1), None);
        assert!(!tree.update(0, 5));
    }

    #[test]
    fn sums_match_known_ranges() {
        let values: Vec<i64> = (1..=8).collect();
        let tree = SegmentTree::new(&values, add);
        assert_eq!(tree.query(0, 8), Some(36));
        assert_eq!(tree.query(2, 5), Some(12));
        assert_eq!(tree.query(7, 8), Some(8));
    }

    #[test]
    fn update_changes_later_queries() {
        let values: Vec<i64> = (1..=8).collect();
        let mut tree = SegmentTree::new(&values, add);
        assert_eq!(tree.query(0, 4), Some(10));
        assert!(tree.update(3, 100));
        assert_eq!(tree.query(0, 4), Some(106));
        assert_eq!(tree.query(3, 4), Some(100));
        assert_eq!(tree.query(4, 8), Some(26));
    }

    #[test]
    fn non_commutative_combine_keeps_index_order() {
        let words: Vec<String> = ["a", "b", "c", "d", "e"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let tree = SegmentTree::new(&words, concat);
        assert_eq!(tree.query(1, 4).as_deref(), Some("bcd"));
        assert_eq!(tree.query(0, 5).as_deref(), Some("abcde"));
        assert_eq!(tree.query(4, 5).as_deref(), Some("e"));
    }

    #[test]
    fn invalid_ranges_and_indices_are_rejected() {
        let values: Vec<i64> = (0..5).collect();
        let mut tree = SegmentTree::new(&values, add);
        assert_eq!(tree.query(3, 3), None);
        assert_eq!(tree.query(4, 2), None);
        assert_eq!(tree.query(0, 6), None);
        assert!(!tree.update(5, 1));
        assert_eq!(tree.query(0, 5), Some(10));
    }

    #[test]
    fn every_range_matches_brute_force() {
        for n in 1..=9 {
            let mut values: Vec<i64> = (0..n).map(|i| ((i * 37 + 11) % 23) as i64).collect();
            let mut tree = SegmentTree::new(&values, minimum);
            for round in 0..2 {
                if round == 1 {
                    values[n / 2] = -5;
                    assert!(tree.update(n / 2, -5));
                }
                for start in 0..n {
                    for end in (start + 1)..=n {
                        let expected = values[start..end].iter().copied().min();
                        assert_eq!(tree.query(start, end), expected);
                    }
                }
            }
        }
    }

    #[test]
    fn get_reads_single_values_and_sees_updates() {
        let values = vec![3_i64, 1, 4];
        let mut tree = SegmentTree::new(&values, add);
        assert_eq!(tree.get(2), Some(&4));
        assert_eq!(tree.get(3), None);
        tree.update(1, 9);
        assert_eq!(tree.get(1), Some(&9));
    }

    #[test]
    fn query_all_covers_the_whole_tree() {
        let values: Vec<i64> = (1..=6).collect();
        let tree = SegmentTree::new(&values, add);
        assert_eq!(tree.query_all(), Some(21));
        let empty: Vec<i64> = Vec::new();
        assert_eq!(SegmentTree::new(&empty, add).query_all(), None);
    }
}
