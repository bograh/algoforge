//! Least-frequently-used cache with frequency buckets.

use std::collections::HashMap;
use std::hash::Hash;

/// An entry, its access count, and its neighbours within its frequency bucket.
#[derive(Debug)]
struct Node<K, V> {
    key: K,
    value: V,
    freq: u64,
    prev: Option<usize>,
    next: Option<usize>,
}

/// The entries that share one access count, ordered from least to most recently used.
#[derive(Debug, Default)]
struct Bucket {
    head: Option<usize>,
    tail: Option<usize>,
}

/// A fixed-capacity cache that evicts the least frequently used entry when full,
/// breaking ties by evicting the least recently used of those entries.
#[derive(Debug)]
pub struct LfuCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    nodes: Vec<Node<K, V>>,
    buckets: HashMap<u64, Bucket>,
    min_freq: u64,
}

impl<K: Hash + Eq + Clone, V> LfuCache<K, V> {
    /// Creates an empty cache that holds at most `_capacity` entries.
    pub fn new(_capacity: usize) -> Self {
        todo!()
    }

    /// Returns the maximum number of entries the cache holds.
    pub fn capacity(&self) -> usize {
        todo!()
    }

    /// Returns the number of entries currently cached.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Returns `true` if `_key` is cached. Does not count as an access.
    pub fn contains(&self, _key: &K) -> bool {
        todo!()
    }

    /// Returns the value for `_key` without counting as an access.
    pub fn peek(&self, _key: &K) -> Option<&V> {
        todo!()
    }

    /// Returns the value for `_key` and counts the read as an access.
    pub fn get(&mut self, _key: &K) -> Option<&V> {
        todo!()
    }

    /// Inserts or updates `_key`, counting the write as an access.
    ///
    /// Returns the entry evicted to make room, if any.
    pub fn put(&mut self, _key: K, _value: V) -> Option<(K, V)> {
        todo!()
    }
}
