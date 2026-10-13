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
        Self {
            intervals: Vec::new(),
        }
    }

    /// Adds every integer in `range`, merging with overlapping or adjacent intervals.
    /// Empty ranges are ignored.
    pub fn insert(&mut self, range: Range<i64>) {
        if range.start >= range.end {
            return;
        }
        // Intervals that overlap or touch the new range form one block [lo, hi).
        let lo = self
            .intervals
            .partition_point(|&(_, end)| end < range.start);
        let hi = self
            .intervals
            .partition_point(|&(start, _)| start <= range.end);
        let (new_start, new_end) = if lo < hi {
            (
                range.start.min(self.intervals[lo].0),
                range.end.max(self.intervals[hi - 1].1),
            )
        } else {
            (range.start, range.end)
        };
        let tail = self.intervals.split_off(hi);
        self.intervals.truncate(lo);
        self.intervals.push((new_start, new_end));
        self.intervals.extend(tail);
    }

    /// Removes every integer in `range`, splitting intervals where needed.
    /// Empty ranges are ignored.
    pub fn remove(&mut self, range: Range<i64>) {
        if range.start >= range.end {
            return;
        }
        // Intervals that overlap the removed range form one block [lo, hi).
        let lo = self
            .intervals
            .partition_point(|&(_, end)| end <= range.start);
        let hi = self
            .intervals
            .partition_point(|&(start, _)| start < range.end);
        if lo >= hi {
            return;
        }
        let mut keep = Vec::new();
        let (first_start, _) = self.intervals[lo];
        let (_, last_end) = self.intervals[hi - 1];
        if first_start < range.start {
            keep.push((first_start, range.start));
        }
        if range.end < last_end {
            keep.push((range.end, last_end));
        }
        let tail = self.intervals.split_off(hi);
        self.intervals.truncate(lo);
        self.intervals.extend(keep);
        self.intervals.extend(tail);
    }

    /// Returns `true` if `value` lies inside one of the intervals.
    pub fn contains(&self, value: i64) -> bool {
        let idx = self.intervals.partition_point(|&(_, end)| end <= value);
        self.intervals
            .get(idx)
            .is_some_and(|&(start, _)| start <= value)
    }

    /// Returns `true` if every integer in `range` is in the set. An empty range is
    /// always covered.
    pub fn covers_range(&self, range: Range<i64>) -> bool {
        if range.start >= range.end {
            return true;
        }
        let idx = self
            .intervals
            .partition_point(|&(_, end)| end <= range.start);
        self.intervals
            .get(idx)
            .is_some_and(|&(start, end)| start <= range.start && range.end <= end)
    }

    /// Returns the number of integers in the set, or `None` if the sum overflows `u64`.
    pub fn total_len(&self) -> Option<u64> {
        let mut total: u64 = 0;
        for &(start, end) in &self.intervals {
            let width = u64::try_from(i128::from(end) - i128::from(start)).ok()?;
            total = total.checked_add(width)?;
        }
        Some(total)
    }

    /// Iterates over the disjoint intervals in ascending order.
    pub fn intervals(&self) -> impl Iterator<Item = Range<i64>> + '_ {
        self.intervals.iter().map(|&(start, end)| start..end)
    }

    /// Returns the number of disjoint intervals.
    pub fn len(&self) -> usize {
        self.intervals.len()
    }

    /// Returns `true` if the set holds no integers.
    pub fn is_empty(&self) -> bool {
        self.intervals.is_empty()
    }
}

impl Default for IntervalSet {
    fn default() -> Self {
        Self::new()
    }
}
