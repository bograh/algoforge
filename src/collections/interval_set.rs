//! Interval set.

use std::ops::Range;

/// A set of integers stored as sorted, disjoint, non-adjacent half-open ranges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntervalSet {
    intervals: Vec<(i64, i64)>,
}

impl IntervalSet {
    /// Creates an empty set.
    pub fn new() -> Self {
        todo!()
    }

    /// Adds every integer in `range`, merging with overlapping or adjacent intervals.
    /// Empty ranges are ignored.
    pub fn insert(&mut self, _range: Range<i64>) {
        todo!()
    }

    /// Removes every integer in `range`, splitting intervals where needed.
    /// Empty ranges are ignored.
    pub fn remove(&mut self, _range: Range<i64>) {
        todo!()
    }

    /// Returns `true` if `value` lies inside one of the intervals.
    pub fn contains(&self, _value: i64) -> bool {
        todo!()
    }

    /// Returns `true` if every integer in `range` is in the set. An empty range is
    /// always covered.
    pub fn covers_range(&self, _range: Range<i64>) -> bool {
        todo!()
    }

    /// Returns the number of integers in the set, or `None` if the sum overflows `u64`.
    pub fn total_len(&self) -> Option<u64> {
        todo!()
    }

    /// Iterates over the disjoint intervals in ascending order.
    pub fn intervals(&self) -> impl Iterator<Item = Range<i64>> + '_ {
        // `todo!()` cannot stand in for an `impl Iterator` return type.
        std::iter::empty()
    }

    /// Returns the number of disjoint intervals.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the set holds no integers.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
