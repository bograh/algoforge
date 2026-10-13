//! Static range-minimum queries with a sparse table.
//!
//! For every power-of-two width `2^k` the table keeps, for each window of that
//! width, the index of its smallest value. A query over `start..end` picks the
//! largest `k` with `2^k <= end - start` and compares the two windows of width
//! `2^k` that begin at `start` and end at `end`. The windows may overlap, which
//! is harmless because taking a minimum twice gives the same answer.
//!
//! - Build: O(n log n) time and space
//! - Query: O(1) time
//! - The table is immutable once built, so queries never allocate

use std::ops::Range;

/// Answers range-minimum queries over a fixed list of values.
///
/// # Examples
///
/// ```
/// use algoforge::collections::sparse_table::SparseTable;
///
/// let table = SparseTable::new(vec![5, 2, 8, 1, 9]);
/// assert_eq!(table.query(0..3), Some(&2));
/// assert_eq!(table.query(3..5), Some(&1));
/// assert_eq!(table.query(2..2), None);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SparseTable<T> {
    values: Vec<T>,
    levels: Vec<Vec<usize>>,
}

impl<T: Ord> SparseTable<T> {
    /// Builds a table that owns `values`.
    pub fn new(values: Vec<T>) -> Self {
        let mut levels: Vec<Vec<usize>> = Vec::new();
        if !values.is_empty() {
            levels.push((0..values.len()).collect());
        }
        let mut half = 1;
        while half * 2 <= values.len() {
            let Some(prev) = levels.last() else { break };
            let next: Vec<usize> = (0..prev.len() - half)
                .map(|i| smaller_index(&values, prev[i], prev[i + half]))
                .collect();
            levels.push(next);
            half *= 2;
        }
        Self { values, levels }
    }

    /// Returns the index of a smallest value in `range`, or `None` if the range
    /// is empty or extends past the end of the table.
    pub fn min_index(&self, range: Range<usize>) -> Option<usize> {
        if range.start >= range.end || range.end > self.len() {
            return None;
        }
        let k = (range.end - range.start).ilog2() as usize;
        let row = &self.levels[k];
        let width = 1_usize << k;
        let left = row[range.start];
        let right = row[range.end - width];
        Some(smaller_index(&self.values, left, right))
    }

    /// Returns the smallest value in `range`, or `None` if the range is empty
    /// or extends past the end of the table.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::sparse_table::SparseTable;
    ///
    /// let table = SparseTable::new(vec!['d', 'b', 'a', 'c']);
    /// assert_eq!(table.query(0..2), Some(&'b'));
    /// assert_eq!(table.query(0..4), Some(&'a'));
    /// assert_eq!(table.query(1..9), None);
    /// ```
    pub fn query(&self, range: Range<usize>) -> Option<&T> {
        self.min_index(range).map(|i| &self.values[i])
    }

    /// Returns the number of values the table was built from.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns `true` if the table was built from no values.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// Returns whichever of two indices points at the smaller value, preferring `a` on ties.
fn smaller_index<T: Ord>(values: &[T], a: usize, b: usize) -> usize {
    if values[b] < values[a] {
        b
    } else {
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg_values(count: usize, seed: u64) -> Vec<i64> {
        let mut state = seed;
        (0..count)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                ((state >> 33) % 100) as i64
            })
            .collect()
    }

    #[test]
    fn empty_table_has_no_ranges() {
        let table = SparseTable::new(Vec::<i32>::new());
        assert!(table.is_empty());
        assert_eq!(table.len(), 0);
        assert_eq!(table.query(0..0), None);
    }

    #[test]
    fn single_value_is_its_own_minimum() {
        let table = SparseTable::new(vec![9]);
        assert_eq!(table.len(), 1);
        assert_eq!(table.query(0..1), Some(&9));
    }

    #[test]
    fn matches_brute_force_on_every_range() {
        let values = lcg_values(37, 42);
        let table = SparseTable::new(values.clone());
        for start in 0..values.len() {
            for end in start + 1..=values.len() {
                let expected = values[start..end].iter().min();
                assert_eq!(table.query(start..end), expected, "range {start}..{end}");
            }
        }
    }

    #[test]
    fn invalid_ranges_return_none() {
        let table = SparseTable::new(vec![1, 2, 3]);
        let (reversed_start, reversed_end) = (3, 1);
        assert_eq!(table.query(2..2), None);
        assert_eq!(table.query(reversed_start..reversed_end), None);
        assert_eq!(table.query(0..4), None);
        assert_eq!(table.query(5..6), None);
    }

    #[test]
    fn works_with_strings() {
        let table = SparseTable::new(vec!["pear", "apple", "fig", "apple"]);
        assert_eq!(table.query(0..3), Some(&"apple"));
        assert_eq!(table.query(0..1), Some(&"pear"));
        assert_eq!(table.query(2..4), Some(&"apple"));
    }

    #[test]
    fn works_without_clone() {
        #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
        struct Reading(u8);

        let table = SparseTable::new(vec![Reading(4), Reading(1), Reading(3)]);
        assert_eq!(table.query(0..3), Some(&Reading(1)));
        assert_eq!(table.query(2..3), Some(&Reading(3)));
    }

    #[test]
    fn min_index_points_at_a_minimum() {
        let table = SparseTable::new(vec![5, 2, 8, 2]);
        assert!(matches!(table.min_index(0..4), Some(1 | 3)));
        assert_eq!(table.min_index(2..3), Some(2));
        assert_eq!(table.min_index(3..3), None);
    }
}
