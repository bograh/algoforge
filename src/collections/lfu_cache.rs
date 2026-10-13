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

    /// Returns the value for `key` and counts the read as an access.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        self.bump(idx);
        Some(&self.nodes[idx].value)
    }

    /// Inserts or updates `key`, counting the write as an access.
    ///
    /// Returns the entry evicted to make room, if any. Updating an existing key
    /// never evicts. A zero-capacity cache returns the rejected pair.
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
