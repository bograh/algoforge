//! Least-recently-used cache with an index-based doubly linked list.

use std::collections::HashMap;
use std::hash::Hash;

/// A cache entry and its neighbours in the recency list, stored by index.
#[derive(Debug)]
struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}

/// A fixed-capacity cache that evicts the least recently used entry when full.
#[derive(Debug)]
pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    nodes: Vec<Node<K, V>>,
    head: Option<usize>,
    tail: Option<usize>,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// Creates an empty cache that holds at most `capacity` entries.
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

    /// Returns `true` if `_key` is cached. Does not change recency.
    pub fn contains(&self, _key: &K) -> bool {
        todo!()
    }

    /// Returns the value for `_key` without changing recency.
    pub fn peek(&self, _key: &K) -> Option<&V> {
        todo!()
    }

    /// Returns the value for `_key` and marks it as most recently used.
    pub fn get(&mut self, _key: &K) -> Option<&V> {
        todo!()
    }

    /// Inserts or updates `_key`, marking it as most recently used.
    ///
    /// Returns the entry evicted to make room, if any.
    pub fn put(&mut self, _key: K, _value: V) -> Option<(K, V)> {
        todo!()
    }
}
