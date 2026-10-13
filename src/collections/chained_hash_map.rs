//! Hash map with separate chaining.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Bucket count of a new map.
const INITIAL_BUCKETS: usize = 8;

/// The map doubles its bucket count when the average chain would exceed this length.
const MAX_AVG_CHAIN: usize = 2;

/// A hash map that stores colliding keys in per-bucket chains.
#[derive(Debug)]
pub struct ChainedHashMap<K, V> {
    buckets: Vec<Vec<(K, V)>>,
    len: usize,
}

impl<K: Hash + Eq, V> ChainedHashMap<K, V> {
    /// Creates an empty map.
    pub fn new() -> Self {
        Self {
            buckets: empty_buckets(INITIAL_BUCKETS),
            len: 0,
        }
    }

    /// Inserts `key` with `value`, returning the value it replaced, if any.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let idx = self.bucket_index(&key);
        if let Some(entry) = self.buckets[idx].iter_mut().find(|entry| entry.0 == key) {
            return Some(std::mem::replace(&mut entry.1, value));
        }
        if self.len + 1 > MAX_AVG_CHAIN * self.buckets.len() {
            let new_len = self.buckets.len() * 2;
            self.resize(new_len);
        }
        let idx = self.bucket_index(&key);
        self.buckets[idx].push((key, value));
        self.len += 1;
        None
    }

    /// Returns a reference to the value stored under `key`.
    pub fn get(&self, key: &K) -> Option<&V> {
        let idx = self.bucket_index(key);
        self.buckets[idx]
            .iter()
            .find(|entry| entry.0 == *key)
            .map(|entry| &entry.1)
    }

    /// Returns a mutable reference to the value stored under `key`.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let idx = self.bucket_index(key);
        self.buckets[idx]
            .iter_mut()
            .find(|entry| entry.0 == *key)
            .map(|entry| &mut entry.1)
    }

    /// Removes `key`, returning its value if it was present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = self.bucket_index(key);
        let pos = self.buckets[idx].iter().position(|entry| entry.0 == *key)?;
        let (_, value) = self.buckets[idx].swap_remove(pos);
        self.len -= 1;
        Some(value)
    }

    /// Returns `true` if `key` is present.
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// Returns the number of entries in the map.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the map holds no entries.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Iterates over the keys in no particular order.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.buckets
            .iter()
            .flat_map(|bucket| bucket.iter().map(|entry| &entry.0))
    }

    fn bucket_index(&self, key: &K) -> usize {
        (hash_of(key) % self.buckets.len() as u64) as usize
    }

    /// Rehashes every entry into a bucket array of `new_len` buckets.
    fn resize(&mut self, new_len: usize) {
        let old = std::mem::replace(&mut self.buckets, empty_buckets(new_len));
        for (key, value) in old.into_iter().flatten() {
            let idx = self.bucket_index(&key);
            self.buckets[idx].push((key, value));
        }
    }
}

impl<K: Hash + Eq, V> Default for ChainedHashMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

fn empty_buckets<K, V>(count: usize) -> Vec<Vec<(K, V)>> {
    (0..count).map(|_| Vec::new()).collect()
}

fn hash_of<K: Hash>(key: &K) -> u64 {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
}
