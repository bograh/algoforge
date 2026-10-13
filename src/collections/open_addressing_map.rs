//! Hash map with open addressing and linear probing.

use std::hash::Hash;

/// One position in the probe table.
#[derive(Debug)]
enum Slot<K, V> {
    /// Never used: ends a probe sequence.
    Empty,
    /// Held an entry that was removed: skipped by lookups, reusable by inserts.
    Deleted,
    /// Holds a live entry.
    Full { key: K, value: V },
}

/// A hash map that resolves collisions by linear probing.
#[derive(Debug)]
pub struct OpenAddressingMap<K, V> {
    slots: Vec<Slot<K, V>>,
    len: usize,
    used: usize,
}

impl<K: Hash + Eq, V> OpenAddressingMap<K, V> {
    /// Creates an empty map.
    pub fn new() -> Self {
        todo!()
    }

    /// Creates an empty map that can hold `_capacity` entries before it grows.
    pub fn with_capacity(_capacity: usize) -> Self {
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

    /// Iterates over the entries in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        std::iter::empty()
    }
}

impl<K: Hash + Eq, V> Default for OpenAddressingMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
