//! Bloom filter.

use std::hash::Hash;

/// A probabilistic set with no false negatives and tunable false positives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BloomFilter {
    bits: Vec<u64>,
    bit_len: usize,
    hash_count: u32,
    len: usize,
}

impl BloomFilter {
    /// Sizes a filter for `expected_items` at the target `false_positive_rate`.
    ///
    /// Returns `None` if the rate is not strictly between 0 and 1.
    pub fn new(_expected_items: usize, _false_positive_rate: f64) -> Option<Self> {
        todo!()
    }

    /// Creates a filter with an explicit number of bits and hash functions.
    ///
    /// Returns `None` if either `bit_len` or `hash_count` is zero.
    pub fn with_bits_and_hashes(_bit_len: usize, _hash_count: u32) -> Option<Self> {
        todo!()
    }

    /// Adds `item` to the filter.
    pub fn insert<T: Hash + ?Sized>(&mut self, _item: &T) {
        todo!()
    }

    /// Returns `false` if `item` was never inserted. A `true` answer may be a
    /// false positive.
    pub fn contains<T: Hash + ?Sized>(&self, _item: &T) -> bool {
        todo!()
    }

    /// Estimates the false positive rate for the number of items inserted so far.
    pub fn estimated_false_positive_rate(&self) -> f64 {
        todo!()
    }

    /// Returns the number of bits in the filter.
    pub fn bit_len(&self) -> usize {
        todo!()
    }

    /// Returns the number of hash functions applied per item.
    pub fn hash_count(&self) -> u32 {
        todo!()
    }

    /// Returns how many times `insert` has been called. Duplicates are counted.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if nothing has been inserted.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
