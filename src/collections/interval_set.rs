//! A set of integers stored as merged half-open ranges.
//!
//! The set keeps a sorted `Vec` of `(start, end)` pairs, where each pair is the
//! half-open range `start..end`. Intervals never overlap and never touch, so
//! two neighbours always have a gap between them. Inserting a range finds the
//! block of intervals it overlaps or touches and replaces that block with one
//! merged interval. Removing a range finds the block it overlaps and keeps only
//! the parts that stick out on either side.
//!
//! - Contains and covers_range: O(log r) search, where r is the interval count
//! - Insert and remove: O(log r) search plus O(r) to shift the tail of the vec
//! - Total length and iteration: O(r)
//! - Space: O(r) pairs of `i64`, which is never more than the number of inserts

use std::ops::Range;

/// A set of integers stored as sorted, disjoint, non-adjacent half-open ranges.
///
/// # Examples
///
/// ```
/// use algoforge::collections::interval_set::IntervalSet;
///
/// let mut set = IntervalSet::new();
/// set.insert(1..4);
/// set.insert(4..6);
/// assert_eq!(set.len(), 1);
/// assert!(set.contains(5));
/// assert!(!set.contains(6));
/// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::interval_set::IntervalSet;
    ///
    /// let mut set = IntervalSet::new();
    /// set.insert(0..3);
    /// set.insert(3..5);
    /// assert_eq!(set.intervals().collect::<Vec<_>>(), [0..5]);
    /// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::interval_set::IntervalSet;
    ///
    /// let mut set = IntervalSet::new();
    /// set.insert(0..10);
    /// set.insert(20..25);
    /// assert_eq!(set.total_len(), Some(15));
    /// ```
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

impl FromIterator<Range<i64>> for IntervalSet {
    /// Builds a set that covers every integer in the given ranges.
    fn from_iter<I: IntoIterator<Item = Range<i64>>>(iter: I) -> Self {
        let mut set = Self::new();
        for range in iter {
            set.insert(range);
        }
        set
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_merges_overlapping_and_adjacent_ranges() {
        let mut set = IntervalSet::new();
        set.insert(1..3);
        set.insert(5..7);
        set.insert(3..5);
        assert!(set.intervals().eq(std::iter::once(1..7)));
        assert_eq!(set.len(), 1);
    }

    #[test]
    fn insert_keeps_disjoint_ranges_sorted() {
        let mut set = IntervalSet::default();
        set.insert(10..12);
        set.insert(1..3);
        assert_eq!(set.intervals().collect::<Vec<_>>(), [1..3, 10..12]);
    }

    #[test]
    fn remove_splits_an_interval() {
        let mut set = IntervalSet::new();
        set.insert(0..10);
        set.remove(3..5);
        assert_eq!(set.intervals().collect::<Vec<_>>(), [0..3, 5..10]);
        assert!(!set.contains(4));
        assert!(set.contains(5));
    }

    #[test]
    fn ranges_are_half_open_and_empty_ranges_are_ignored() {
        let mut set = IntervalSet::new();
        set.insert(0..5);
        set.insert(7..7);
        assert!(set.contains(0));
        assert!(set.contains(4));
        assert!(!set.contains(5));
        assert!(!set.contains(-1));
        assert_eq!(set.len(), 1);
    }

    #[test]
    fn covers_range_needs_one_interval_to_hold_the_whole_range() {
        let mut set = IntervalSet::new();
        set.insert(0..5);
        set.insert(10..20);
        assert!(set.covers_range(2..4));
        assert!(set.covers_range(10..20));
        assert!(!set.covers_range(4..6));
        assert!(!set.covers_range(5..10));
        assert!(set.covers_range(3..3));
    }

    #[test]
    fn total_len_sums_widths() {
        let mut set = IntervalSet::new();
        set.insert(0..10);
        set.insert(20..25);
        assert_eq!(set.total_len(), Some(15));
        assert_eq!(IntervalSet::new().total_len(), Some(0));
    }

    #[test]
    fn total_len_handles_the_full_i64_span() {
        let mut set = IntervalSet::new();
        set.insert(i64::MIN..i64::MAX);
        assert_eq!(set.total_len(), Some(u64::MAX));
    }

    #[test]
    fn collect_merges_ranges_from_an_iterator() {
        let set: IntervalSet = [0..2, 2..4, 10..11, 5..5].into_iter().collect();
        assert_eq!(set.intervals().collect::<Vec<_>>(), [0..4, 10..11]);
    }
}
