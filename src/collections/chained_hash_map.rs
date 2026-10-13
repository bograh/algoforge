//! Hash map with separate chaining.

use std::hash::Hash;

/// A hash map that stores colliding keys in per-bucket chains.
#[derive(Debug)]
pub struct ChainedHashMap<K, V> {
    buckets: Vec<Vec<(K, V)>>,
    len: usize,
}

impl<K: Hash + Eq, V> ChainedHashMap<K, V> {
    /// Creates an empty map.
    pub fn new() -> Self {
        todo!()
    }

    /// Inserts `_key` with `_value`, returning the value it replaced, if any.
    pub fn insert(&mut self, _key: K, _value: V) -> Option<V> {
        todo!()
    }

    /// Returns a reference to the value stored under `_key`.
    pub fn get(&self, _key: &K) -> Option<&V> {
        todo!()
    }

    /// Returns a mutable reference to the value stored under `_key`.
    pub fn get_mut(&mut self, _key: &K) -> Option<&mut V> {
        todo!()
    }

    /// Removes `_key`, returning its value if it was present.
    pub fn remove(&mut self, _key: &K) -> Option<V> {
        todo!()
    }

    /// Returns `true` if `_key` is present.
    pub fn contains_key(&self, _key: &K) -> bool {
        todo!()
    }

    /// Returns the number of entries in the map.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the map holds no entries.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Iterates over the keys in no particular order.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        std::iter::empty()
    }
}

impl<K: Hash + Eq, V> Default for ChainedHashMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
