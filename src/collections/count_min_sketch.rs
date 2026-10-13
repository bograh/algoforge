//! Count-min sketch.
//!
//! A fixed-size table of counters that estimates how often each item was added,
//! using far less memory than one counter per distinct item. The table has
//! `depth` rows of `width` counters. Each row hashes an item to one column with
//! its own hash function, which is made by hashing the row number first.
//! `add` increments one counter per row, and `estimate` returns the smallest of
//! the counters an item maps to.
//!
//! Collisions only ever add counts to a counter, never remove them, so an
//! estimate never undercounts. Other items that share every counter with an
//! item can still push its estimate up.
//!
//! - `add` and `estimate`: O(depth) hashes each, independent of the item count
//! - Space: O(width * depth), fixed when the sketch is created
//! - Hashing uses `DefaultHasher::new()`, so results are repeatable within a
//!   Rust release, but the hash function is not guaranteed across releases

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// A fixed-size table of counters that estimates how often each item was added.
///
/// # Examples
///
/// ```
/// use algoforge::collections::count_min_sketch::CountMinSketch;
///
/// let mut sketch = CountMinSketch::new(256, 4).unwrap();
/// for word in "the cat and the hat".split(' ') {
///     sketch.add(word, 1);
/// }
/// assert!(sketch.estimate("the") >= 2);
/// assert_eq!(sketch.total(), 5);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountMinSketch {
    width: usize,
    depth: usize,
    counters: Vec<u64>,
    total: u64,
}

impl CountMinSketch {
    /// Creates a sketch with `depth` rows of `width` counters each.
    ///
    /// Returns `None` if either dimension is zero or the table size overflows.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::count_min_sketch::CountMinSketch;
    ///
    /// assert!(CountMinSketch::new(0, 4).is_none());
    /// let sketch = CountMinSketch::new(64, 3).unwrap();
    /// assert_eq!((sketch.width(), sketch.depth()), (64, 3));
    /// ```
    pub fn new(width: usize, depth: usize) -> Option<Self> {
        if width == 0 || depth == 0 {
            return None;
        }
        let cells = width.checked_mul(depth)?;
        Some(Self {
            width,
            depth,
            counters: vec![0; cells],
            total: 0,
        })
    }

    /// Sizes a sketch from an error bound and a failure probability.
    ///
    /// With `width = ceil(e / epsilon)` and `depth = ceil(ln(1 / delta))`, an
    /// estimate exceeds the true count by at most `epsilon * total()` with
    /// probability at least `1 - delta`. Returns `None` unless `epsilon` and
    /// `delta` are both in the open interval `(0, 1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::count_min_sketch::CountMinSketch;
    ///
    /// let sketch = CountMinSketch::with_error_bounds(0.01, 0.01).unwrap();
    /// assert_eq!((sketch.width(), sketch.depth()), (272, 5));
    /// assert!(CountMinSketch::with_error_bounds(0.0, 0.01).is_none());
    /// ```
    pub fn with_error_bounds(epsilon: f64, delta: f64) -> Option<Self> {
        let valid = epsilon > 0.0 && epsilon < 1.0 && delta > 0.0 && delta < 1.0;
        if !valid {
            return None;
        }
        let width = (std::f64::consts::E / epsilon).ceil() as usize;
        let depth = (1.0 / delta).ln().ceil() as usize;
        Self::new(width, depth)
    }

    /// Adds `count` occurrences of `item`.
    pub fn add<T: Hash + ?Sized>(&mut self, item: &T, count: u64) {
        for row in 0..self.depth {
            let cell = self.cell(row, item);
            self.counters[cell] = self.counters[cell].saturating_add(count);
        }
        self.total = self.total.saturating_add(count);
    }

    /// Returns an estimate of how many times `item` was added.
    ///
    /// The estimate never undercounts. Other items that share a counter can
    /// make it too high, so taking the minimum over the rows keeps that small.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::count_min_sketch::CountMinSketch;
    ///
    /// let mut sketch = CountMinSketch::new(128, 4).unwrap();
    /// sketch.add(&7u64, 5);
    /// assert!(sketch.estimate(&7u64) >= 5);
    /// ```
    pub fn estimate<T: Hash + ?Sized>(&self, item: &T) -> u64 {
        (0..self.depth)
            .map(|row| self.counters[self.cell(row, item)])
            .min()
            .unwrap_or(0)
    }

    /// Returns the sum of all counts added so far.
    pub fn total(&self) -> u64 {
        self.total
    }

    /// Returns the number of counters in each row.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Returns the number of rows, each with its own hash function.
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// Returns `true` if no counts have been added.
    pub fn is_empty(&self) -> bool {
        self.total == 0
    }

    /// Returns the index into `counters` that `item` maps to in row `row`.
    fn cell<T: Hash + ?Sized>(&self, row: usize, item: &T) -> usize {
        let mut hasher = DefaultHasher::new();
        // Hashing the row number first gives every row its own hash function.
        (row as u64).hash(&mut hasher);
        item.hash(&mut hasher);
        let column = hasher.finish() % self.width as u64;
        row * self.width + column as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_rejects_zero_dimensions() {
        assert!(CountMinSketch::new(0, 4).is_none());
        assert!(CountMinSketch::new(4, 0).is_none());
        let sketch = CountMinSketch::new(8, 3).unwrap();
        assert_eq!(sketch.width(), 8);
        assert_eq!(sketch.depth(), 3);
        assert!(sketch.is_empty());
    }

    #[test]
    fn new_rejects_overflowing_table_size() {
        assert!(CountMinSketch::new(usize::MAX, 2).is_none());
    }

    #[test]
    fn unseen_items_estimate_zero() {
        let sketch = CountMinSketch::new(64, 4).unwrap();
        assert_eq!(sketch.estimate("ghost"), 0);
        assert_eq!(sketch.total(), 0);
    }

    #[test]
    fn counts_are_exact_when_items_do_not_collide() {
        let mut sketch = CountMinSketch::new(4096, 4).unwrap();
        sketch.add("apple", 3);
        sketch.add("apple", 2);
        sketch.add("pear", 7);
        assert_eq!(sketch.estimate("apple"), 5);
        assert_eq!(sketch.estimate("pear"), 7);
        assert_eq!(sketch.total(), 12);
    }

    #[test]
    fn estimates_never_undercount() {
        let mut sketch = CountMinSketch::new(16, 4).unwrap();
        let counts: Vec<u64> = (0..100u64).map(|i| i % 7 + 1).collect();
        for (i, &count) in counts.iter().enumerate() {
            sketch.add(&i, count);
        }
        for (i, &count) in counts.iter().enumerate() {
            assert!(sketch.estimate(&i) >= count);
        }
        assert_eq!(sketch.total(), counts.iter().sum::<u64>());
    }

    #[test]
    fn repeated_adds_accumulate() {
        let mut sketch = CountMinSketch::new(1024, 3).unwrap();
        for _ in 0..10 {
            sketch.add(&42u32, 1);
        }
        assert_eq!(sketch.estimate(&42u32), 10);
        assert!(!sketch.is_empty());
    }

    #[test]
    fn zero_count_changes_nothing() {
        let mut sketch = CountMinSketch::new(32, 2).unwrap();
        sketch.add("x", 0);
        assert!(sketch.is_empty());
        assert_eq!(sketch.estimate("x"), 0);
    }

    #[test]
    fn error_bounds_pick_standard_dimensions() {
        let sketch = CountMinSketch::with_error_bounds(0.01, 0.01).unwrap();
        assert_eq!(sketch.width(), 272);
        assert_eq!(sketch.depth(), 5);
    }

    #[test]
    fn error_bounds_reject_values_outside_the_open_interval() {
        assert!(CountMinSketch::with_error_bounds(0.0, 0.1).is_none());
        assert!(CountMinSketch::with_error_bounds(1.0, 0.1).is_none());
        assert!(CountMinSketch::with_error_bounds(0.1, 0.0).is_none());
        assert!(CountMinSketch::with_error_bounds(0.1, 1.5).is_none());
        assert!(CountMinSketch::with_error_bounds(f64::NAN, 0.1).is_none());
    }
}
