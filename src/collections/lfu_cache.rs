//! Least-frequently-used cache with frequency buckets.
//!
//! Every cached entry has an access count, and entries that share a count form a
//! bucket. Each bucket is an index-linked list kept in recency order, so its head
//! is the least recently used entry of that count. A `min_freq` field tracks the
//! lowest non-empty count, which means the eviction victim is always found in
//! constant time. Each access moves an entry from its bucket to the bucket one
//! count higher.
//!
//! - get, put, peek, frequency and contains: O(1) expected time
//! - Space: O(capacity)
//! - No `unsafe`: buckets link nodes by index into one `Vec`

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
///
/// # Examples
///
/// ```
/// use algoforge::collections::lfu_cache::LfuCache;
///
/// let mut cache = LfuCache::new(2);
/// cache.put("a", 1);
/// cache.put("b", 2);
/// assert_eq!(cache.get(&"a"), Some(&1));
/// assert_eq!(cache.put("c", 3), Some(("b", 2)));
/// assert!(cache.contains(&"a"));
/// ```
#[derive(Debug)]
pub struct LfuCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    nodes: Vec<Node<K, V>>,
    buckets: HashMap<u64, Bucket>,
    min_freq: u64,
}

impl<K: Hash + Eq + Clone, V> LfuCache<K, V> {
    /// Creates an empty cache that holds at most `capacity` entries.
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            map: HashMap::new(),
            nodes: Vec::new(),
            buckets: HashMap::new(),
            min_freq: 0,
        }
    }

    /// Returns the maximum number of entries the cache holds.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Returns the number of entries currently cached.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns `true` if the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns `true` if `key` is cached. Does not count as an access.
    pub fn contains(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    /// Returns the value for `key` without counting as an access.
    pub fn peek(&self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        Some(&self.nodes[idx].value)
    }

    /// Returns how many reads and writes `key` has seen, or `None` if it is not cached.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::lfu_cache::LfuCache;
    ///
    /// let mut cache = LfuCache::new(4);
    /// cache.put("k", 0);
    /// cache.get(&"k");
    /// assert_eq!(cache.frequency(&"k"), Some(2));
    /// ```
    pub fn frequency(&self, key: &K) -> Option<u64> {
        let idx = *self.map.get(key)?;
        Some(self.nodes[idx].freq)
    }

    /// Returns the value for `key` and counts the read as an access.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::lfu_cache::LfuCache;
    ///
    /// let mut cache = LfuCache::new(2);
    /// cache.put(1, "one");
    /// cache.put(2, "two");
    /// assert_eq!(cache.get(&1), Some(&"one"));
    /// assert_eq!(cache.get(&3), None);
    /// ```
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        self.bump(idx);
        Some(&self.nodes[idx].value)
    }

    /// Inserts or updates `key`, counting the write as an access.
    ///
    /// Returns the entry evicted to make room, if any. Updating an existing key
    /// never evicts. A zero-capacity cache returns the rejected pair.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::lfu_cache::LfuCache;
    ///
    /// let mut cache = LfuCache::new(1);
    /// assert_eq!(cache.put('x', 1), None);
    /// assert_eq!(cache.put('y', 2), Some(('x', 1)));
    /// ```
    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if let Some(&idx) = self.map.get(&key) {
            self.nodes[idx].value = value;
            self.bump(idx);
            return None;
        }
        if self.capacity == 0 {
            return Some((key, value));
        }
        if self.nodes.len() < self.capacity {
            let idx = self.nodes.len();
            self.nodes.push(Node {
                key: key.clone(),
                value,
                freq: 1,
                prev: None,
                next: None,
            });
            self.map.insert(key, idx);
            self.min_freq = 1;
            self.attach(idx);
            return None;
        }
        let Some(victim) = self.buckets.get(&self.min_freq).and_then(|b| b.head) else {
            return Some((key, value));
        };
        self.detach(victim);
        self.map.remove(&self.nodes[victim].key);
        let old_key = std::mem::replace(&mut self.nodes[victim].key, key.clone());
        let old_value = std::mem::replace(&mut self.nodes[victim].value, value);
        self.nodes[victim].freq = 1;
        self.map.insert(key, victim);
        self.min_freq = 1;
        self.attach(victim);
        Some((old_key, old_value))
    }

    /// Moves node `idx` from its frequency bucket to the next one, as the newest entry.
    fn bump(&mut self, idx: usize) {
        let freq = self.nodes[idx].freq;
        self.detach(idx);
        if freq == self.min_freq && !self.buckets.contains_key(&freq) {
            self.min_freq = freq + 1;
        }
        self.nodes[idx].freq = freq + 1;
        self.attach(idx);
    }

    /// Appends node `idx` to the tail of the bucket for its current frequency.
    fn attach(&mut self, idx: usize) {
        let freq = self.nodes[idx].freq;
        let bucket = self.buckets.entry(freq).or_default();
        let old_tail = bucket.tail.replace(idx);
        if bucket.head.is_none() {
            bucket.head = Some(idx);
        }
        self.nodes[idx].prev = old_tail;
        self.nodes[idx].next = None;
        if let Some(tail) = old_tail {
            self.nodes[tail].next = Some(idx);
        }
    }

    /// Unlinks node `idx` from its frequency bucket, dropping the bucket if it empties.
    fn detach(&mut self, idx: usize) {
        let freq = self.nodes[idx].freq;
        let prev = self.nodes[idx].prev;
        let next = self.nodes[idx].next;
        if let Some(p) = prev {
            self.nodes[p].next = next;
        }
        if let Some(n) = next {
            self.nodes[n].prev = prev;
        }
        let Some(bucket) = self.buckets.get_mut(&freq) else {
            return;
        };
        if prev.is_none() {
            bucket.head = next;
        }
        if next.is_none() {
            bucket.tail = prev;
        }
        if bucket.head.is_none() {
            self.buckets.remove(&freq);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference entry: (key, value, access count, tick of last access).
    type Entry = (i64, i64, u64, u64);

    fn model_put(
        model: &mut Vec<Entry>,
        capacity: usize,
        tick: &mut u64,
        key: i64,
        value: i64,
    ) -> Option<(i64, i64)> {
        *tick += 1;
        if let Some(entry) = model.iter_mut().find(|e| e.0 == key) {
            entry.1 = value;
            entry.2 += 1;
            entry.3 = *tick;
            return None;
        }
        if capacity == 0 {
            return Some((key, value));
        }
        let mut evicted = None;
        if model.len() == capacity {
            let victim = model
                .iter()
                .enumerate()
                .min_by_key(|(_, e)| (e.2, e.3))
                .map(|(i, _)| i);
            if let Some(i) = victim {
                let (k, v, _, _) = model.swap_remove(i);
                evicted = Some((k, v));
            }
        }
        model.push((key, value, 1, *tick));
        evicted
    }

    fn model_get(model: &mut [Entry], tick: &mut u64, key: i64) -> Option<i64> {
        *tick += 1;
        let entry = model.iter_mut().find(|e| e.0 == key)?;
        entry.2 += 1;
        entry.3 = *tick;
        Some(entry.1)
    }

    #[test]
    fn new_cache_is_empty() {
        let mut cache: LfuCache<i32, &str> = LfuCache::new(2);
        assert!(cache.is_empty());
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.capacity(), 2);
        assert_eq!(cache.get(&1), None);
    }

    #[test]
    fn evicts_least_frequently_used() {
        let mut cache = LfuCache::new(2);
        cache.put(1, "a");
        cache.put(2, "b");
        assert_eq!(cache.get(&1), Some(&"a"));
        assert_eq!(cache.put(3, "c"), Some((2, "b")));
        assert!(cache.contains(&1));
        assert!(cache.contains(&3));
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn ties_are_broken_by_least_recently_used() {
        let mut cache = LfuCache::new(3);
        cache.put(1, "a");
        cache.put(2, "b");
        cache.put(3, "c");
        assert_eq!(cache.put(4, "d"), Some((1, "a")));
        assert_eq!(cache.get(&2), Some(&"b"));
        assert_eq!(cache.put(5, "e"), Some((3, "c")));
    }

    #[test]
    fn frequency_beats_recency() {
        let mut cache = LfuCache::new(2);
        cache.put(1, "a");
        cache.get(&1);
        cache.get(&1);
        cache.put(2, "b");
        assert_eq!(cache.put(3, "c"), Some((2, "b")));
        assert_eq!(cache.get(&1), Some(&"a"));
    }

    #[test]
    fn updating_existing_key_counts_as_access() {
        let mut cache = LfuCache::new(2);
        cache.put(1, "a");
        cache.put(2, "b");
        assert_eq!(cache.put(1, "z"), None);
        assert_eq!(cache.put(3, "c"), Some((2, "b")));
        assert_eq!(cache.get(&1), Some(&"z"));
    }

    #[test]
    fn peek_does_not_count_as_access() {
        let mut cache = LfuCache::new(2);
        cache.put(1, "a");
        cache.put(2, "b");
        cache.get(&2);
        assert_eq!(cache.peek(&1), Some(&"a"));
        assert_eq!(cache.peek(&1), Some(&"a"));
        assert_eq!(cache.put(3, "c"), Some((1, "a")));
    }

    #[test]
    fn zero_capacity_hands_back_every_entry() {
        let mut cache = LfuCache::new(0);
        assert_eq!(cache.put(1, "a"), Some((1, "a")));
        assert!(cache.is_empty());
        assert_eq!(cache.get(&1), None);
    }

    #[test]
    fn matches_reference_model_on_random_operations() {
        let capacity = 4;
        let mut cache = LfuCache::new(capacity);
        let mut model = Vec::new();
        let mut tick = 0;
        let mut state = 7_u64;
        for _ in 0..500 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let key = ((state >> 33) % 9) as i64;
            let value = ((state >> 40) % 1000) as i64;
            if state % 3 == 0 {
                let expected = model_get(&mut model, &mut tick, key);
                assert_eq!(cache.get(&key).copied(), expected);
            } else {
                let expected = model_put(&mut model, capacity, &mut tick, key, value);
                assert_eq!(cache.put(key, value), expected);
            }
            assert_eq!(cache.len(), model.len());
        }
    }

    #[test]
    fn frequency_counts_reads_and_writes() {
        let mut cache = LfuCache::new(2);
        assert_eq!(cache.frequency(&1), None);
        cache.put(1, "a");
        assert_eq!(cache.frequency(&1), Some(1));
        cache.get(&1);
        cache.put(1, "b");
        assert_eq!(cache.frequency(&1), Some(3));
        cache.peek(&1);
        assert_eq!(cache.frequency(&1), Some(3));
    }
}
