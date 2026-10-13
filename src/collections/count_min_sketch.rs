//! Count-min sketch.

use std::hash::Hash;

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
    pub fn new(_width: usize, _depth: usize) -> Option<Self> {
        todo!()
    }

    /// Adds `count` occurrences of `item`.
    pub fn add<T: Hash + ?Sized>(&mut self, _item: &T, _count: u64) {
        todo!()
    }

    /// Returns an estimate of how many times `item` was added.
    pub fn estimate<T: Hash + ?Sized>(&self, _item: &T) -> u64 {
        todo!()
    }

    /// Returns the sum of all counts added so far.
    pub fn total(&self) -> u64 {
        todo!()
    }

    /// Returns the number of counters in each row.
    pub fn width(&self) -> usize {
        todo!()
    }

    /// Returns the number of rows, each with its own hash function.
    pub fn depth(&self) -> usize {
        todo!()
    }

    /// Returns `true` if no counts have been added.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
