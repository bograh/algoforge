//! Count-min sketch.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// A fixed-size table of counters that estimates how often each item was added.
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
