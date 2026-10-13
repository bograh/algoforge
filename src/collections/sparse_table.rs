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
