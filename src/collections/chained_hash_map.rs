//! Hash map with separate chaining.
//!
//! Each bucket is a `Vec` of `(key, value)` pairs. A key hashes to one bucket and
//! a lookup scans only that bucket's chain. The bucket array doubles once the
//! average chain would exceed two entries, so chains stay short. After heavy
//! removal the array halves again, which keeps memory in step with the live
//! entries.
//!
//! - get, insert, remove, get_mut and contains_key: O(1) expected time, O(n)
//!   worst case when every key lands in one bucket
//! - Resize: O(n) per resize, amortised O(1) per insert
//! - Space: O(n) entries plus the bucket array
//! - Hashing uses the standard library's `DefaultHasher` with fixed keys, so it
//!   offers no protection against adversarial keys that all collide

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Bucket count of a new map.
const INITIAL_BUCKETS: usize = 8;

/// The map doubles its bucket count when the average chain would exceed this length.
const MAX_AVG_CHAIN: usize = 2;

/// A hash map that stores colliding keys in per-bucket chains.
///
/// # Examples
///
/// ```
/// use algoforge::collections::chained_hash_map::ChainedHashMap;
///
/// let mut map = ChainedHashMap::new();
/// assert_eq!(map.insert("pears", 4), None);
/// assert_eq!(map.insert("pears", 6), Some(4));
/// assert_eq!(map.get(&"pears"), Some(&6));
/// assert_eq!(map.remove(&"pears"), Some(6));
/// assert!(map.is_empty());
/// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::chained_hash_map::ChainedHashMap;
    ///
    /// let mut map = ChainedHashMap::new();
    /// assert_eq!(map.insert(1, "one"), None);
    /// assert_eq!(map.insert(1, "uno"), Some("one"));
    /// assert_eq!(map.len(), 1);
    /// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::chained_hash_map::ChainedHashMap;
    ///
    /// let mut map = ChainedHashMap::new();
    /// map.insert("x", 10);
    /// assert_eq!(map.get(&"x"), Some(&10));
    /// assert_eq!(map.get(&"y"), None);
    /// ```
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
        // Shrink once the average chain falls below one eighth of an entry per bucket.
        if self.buckets.len() > INITIAL_BUCKETS && self.len * 8 < self.buckets.len() {
            let new_len = self.buckets.len() / 2;
            self.resize(new_len);
        }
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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::chained_hash_map::ChainedHashMap;
    ///
    /// let mut map = ChainedHashMap::new();
    /// for n in 1..=5 {
    ///     map.insert(n, n * 10);
    /// }
    /// map.remove(&3);
    /// let mut keys: Vec<i32> = map.keys().copied().collect();
    /// keys.sort();
    /// assert_eq!(keys, [1, 2, 4, 5]);
    /// ```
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn new_map_is_empty() {
        let map: ChainedHashMap<&str, i32> = ChainedHashMap::new();
        assert!(map.is_empty());
        assert_eq!(map.len(), 0);
        assert_eq!(map.get(&"missing"), None);
        assert_eq!(map.keys().count(), 0);
    }

    #[test]
    fn insert_replaces_value_and_returns_old() {
        let mut map = ChainedHashMap::new();
        assert_eq!(map.insert("a", 1), None);
        assert_eq!(map.insert("a", 2), Some(1));
        assert_eq!(map.get(&"a"), Some(&2));
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn remove_keeps_other_keys_reachable() {
        let mut map = ChainedHashMap::new();
        for key in 0..100 {
            map.insert(key, key * 2);
        }
        for key in (0..100).step_by(3) {
            assert_eq!(map.remove(&key), Some(key * 2));
        }
        for key in 0..100 {
            let expected = if key % 3 == 0 { None } else { Some(key * 2) };
            assert_eq!(map.get(&key).copied(), expected);
        }
        assert_eq!(map.remove(&0), None);
    }

    #[test]
    fn resizing_keeps_every_entry() {
        let mut map = ChainedHashMap::new();
        for key in 0..1000 {
            map.insert(key, key + 1);
        }
        assert_eq!(map.len(), 1000);
        assert!(map.buckets.len() > INITIAL_BUCKETS);
        assert!((0..1000).all(|key| map.get(&key) == Some(&(key + 1))));
    }

    #[test]
    fn get_mut_edits_in_place() {
        let mut map = ChainedHashMap::new();
        map.insert("hits", 1);
        if let Some(hits) = map.get_mut(&"hits") {
            *hits += 41;
        }
        assert_eq!(map.get(&"hits"), Some(&42));
    }

    #[test]
    fn keys_visits_each_live_key_once() {
        let mut map = ChainedHashMap::new();
        for key in 1..=50 {
            map.insert(key, ());
        }
        map.remove(&7);
        let mut keys: Vec<i32> = map.keys().copied().collect();
        keys.sort();
        let expected: Vec<i32> = (1..=50).filter(|&k| k != 7).collect();
        assert_eq!(keys, expected);
    }

    #[test]
    fn matches_std_hash_map_on_random_operations() {
        let mut map = ChainedHashMap::new();
        let mut reference = HashMap::new();
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        for _ in 0..2000 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let key = (state >> 40) % 300;
            let value = (state >> 33) as u32;
            match (state >> 20) % 3 {
                0 => assert_eq!(map.insert(key, value), reference.insert(key, value)),
                1 => assert_eq!(map.remove(&key), reference.remove(&key)),
                _ => assert_eq!(map.get(&key), reference.get(&key)),
            }
            assert_eq!(map.len(), reference.len());
        }
        for (key, value) in &reference {
            assert_eq!(map.get(key), Some(value));
        }
    }

    #[test]
    fn shrinks_after_heavy_removal() {
        let mut map = ChainedHashMap::new();
        for key in 0..1000 {
            map.insert(key, key);
        }
        for key in 10..1000 {
            assert_eq!(map.remove(&key), Some(key));
        }
        assert_eq!(map.len(), 10);
        assert!(map.buckets.len() < 100);
        assert!((0..10).all(|key| map.get(&key) == Some(&key)));
    }
}
