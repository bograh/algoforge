//! Static range-minimum queries with a sparse table.

use std::cmp::min;
use std::ops::Range;

/// Answers range-minimum queries over a fixed slice of values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SparseTable<T> {
    levels: Vec<Vec<T>>,
}

impl<T: Ord + Clone> SparseTable<T> {
    /// Builds a table over a copy of `values`.
    pub fn new(values: &[T]) -> Self {
        let mut levels = Vec::new();
        if values.is_empty() {
            return Self { levels };
        }
        levels.push(values.to_vec());
        let mut half = 1;
        while half * 2 <= values.len() {
            let Some(prev) = levels.last() else { break };
            let next: Vec<T> = (0..prev.len() - half)
                .map(|i| min(&prev[i], &prev[i + half]).clone())
                .collect();
            levels.push(next);
            half *= 2;
        }
        Self { levels }
    }

    /// Returns the smallest value in `range`, or `None` if the range is empty
    /// or extends past the end of the table.
    pub fn query(&self, range: Range<usize>) -> Option<&T> {
        if range.start >= range.end || range.end > self.len() {
            return None;
        }
        let k = (range.end - range.start).ilog2() as usize;
        let row = &self.levels[k];
        let width = 1_usize << k;
        Some(min(&row[range.start], &row[range.end - width]))
    }

    /// Returns the number of values the table was built from.
    pub fn len(&self) -> usize {
        self.levels.first().map_or(0, Vec::len)
    }

    /// Returns `true` if the table was built from no values.
    pub fn is_empty(&self) -> bool {
        self.levels.is_empty()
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
        let table: SparseTable<i32> = SparseTable::new(&[]);
        assert!(table.is_empty());
        assert_eq!(table.len(), 0);
        assert_eq!(table.query(0..0), None);
    }

    #[test]
    fn single_value_is_its_own_minimum() {
        let table = SparseTable::new(&[9]);
        assert_eq!(table.len(), 1);
        assert_eq!(table.query(0..1), Some(&9));
    }

    #[test]
    fn matches_brute_force_on_every_range() {
        let values = lcg_values(37, 42);
        let table = SparseTable::new(&values);
        for start in 0..values.len() {
            for end in start + 1..=values.len() {
                let expected = values[start..end].iter().min();
                assert_eq!(table.query(start..end), expected, "range {start}..{end}");
            }
        }
    }

    #[test]
    fn invalid_ranges_return_none() {
        let table = SparseTable::new(&[1, 2, 3]);
        let (reversed_start, reversed_end) = (3, 1);
        assert_eq!(table.query(2..2), None);
        assert_eq!(table.query(reversed_start..reversed_end), None);
        assert_eq!(table.query(0..4), None);
        assert_eq!(table.query(5..6), None);
    }

    #[test]
    fn works_with_strings() {
        let table = SparseTable::new(&["pear", "apple", "fig", "apple"]);
        assert_eq!(table.query(0..3), Some(&"apple"));
        assert_eq!(table.query(0..1), Some(&"pear"));
        assert_eq!(table.query(2..4), Some(&"apple"));
    }
}
