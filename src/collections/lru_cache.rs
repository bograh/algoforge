//! Least-recently-used cache with an index-based doubly linked list.
//!
//! Entries live in a `Vec` of nodes. Each node links to its neighbours by index,
//! and a `HashMap` maps every key to the index of its node. Together they keep the
//! entries in order from most to least recently used, so a lookup, an insert or an
//! eviction costs one hash operation plus a few index updates. Eviction reuses the
//! tail node's slot, so the arena never grows past the capacity.
//!
//! - get, put, peek and contains: O(1) expected time
//! - iter: O(1) per item
//! - Space: O(capacity)
//! - No `unsafe`: the links are plain indices, not pointers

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
///
/// # Examples
///
/// ```
/// use algoforge::collections::lru_cache::LruCache;
///
/// let mut cache = LruCache::new(2);
/// cache.put("a", 1);
/// cache.put("b", 2);
/// assert_eq!(cache.get(&"a"), Some(&1));
/// assert_eq!(cache.put("c", 3), Some(("b", 2)));
/// assert!(!cache.contains(&"b"));
/// ```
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
    ///
    /// A capacity of zero is allowed: such a cache stores nothing and hands
    /// every inserted entry straight back from [`LruCache::put`].
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            map: HashMap::new(),
            nodes: Vec::new(),
            head: None,
            tail: None,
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

    /// Returns `true` if `key` is cached. Does not change recency.
    pub fn contains(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    /// Returns the value for `key` without changing recency.
    pub fn peek(&self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        Some(&self.nodes[idx].value)
    }

    /// Returns the value for `key` and marks it as most recently used.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::lru_cache::LruCache;
    ///
    /// let mut cache = LruCache::new(2);
    /// cache.put(1, "one");
    /// cache.put(2, "two");
    /// assert_eq!(cache.get(&1), Some(&"one"));
    /// assert_eq!(cache.get(&3), None);
    /// ```
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        self.touch(idx);
        Some(&self.nodes[idx].value)
    }

    /// Inserts or updates `key`, marking it as most recently used.
    ///
    /// Returns the entry evicted to make room, if any. Updating an existing key
    /// never evicts and returns `None`. A zero-capacity cache returns the
    /// rejected pair.
    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if let Some(&idx) = self.map.get(&key) {
            self.nodes[idx].value = value;
            self.touch(idx);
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
                prev: None,
                next: None,
            });
            self.map.insert(key, idx);
            self.push_front(idx);
            return None;
        }
        let Some(idx) = self.tail else {
            return Some((key, value));
        };
        self.unlink(idx);
        self.map.remove(&self.nodes[idx].key);
        let old_key = std::mem::replace(&mut self.nodes[idx].key, key.clone());
        let old_value = std::mem::replace(&mut self.nodes[idx].value, value);
        self.map.insert(key, idx);
        self.push_front(idx);
        Some((old_key, old_value))
    }

    /// Detaches node `idx` from the recency list, fixing up head and tail.
    fn unlink(&mut self, idx: usize) {
        let prev = self.nodes[idx].prev;
        let next = self.nodes[idx].next;
        match prev {
            Some(p) => self.nodes[p].next = next,
            None => self.head = next,
        }
        match next {
            Some(n) => self.nodes[n].prev = prev,
            None => self.tail = prev,
        }
    }

    /// Links the detached node `idx` in as the new head.
    fn push_front(&mut self, idx: usize) {
        self.nodes[idx].prev = None;
        self.nodes[idx].next = self.head;
        match self.head {
            Some(old_head) => self.nodes[old_head].prev = Some(idx),
            None => self.tail = Some(idx),
        }
        self.head = Some(idx);
    }

    /// Moves node `idx` to the front of the recency list.
    fn touch(&mut self, idx: usize) {
        if self.head != Some(idx) {
            self.unlink(idx);
            self.push_front(idx);
        }
    }
}

impl<K, V> LruCache<K, V> {
    /// Iterates over entries from most to least recently used, without changing recency.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::lru_cache::LruCache;
    ///
    /// let mut cache = LruCache::new(3);
    /// for n in 1..=3 {
    ///     cache.put(n, n * n);
    /// }
    /// cache.get(&1);
    /// let order: Vec<i32> = cache.iter().map(|(key, _)| *key).collect();
    /// assert_eq!(order, [1, 3, 2]);
    /// ```
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter {
            cache: self,
            next: self.head,
        }
    }
}

/// Iterator over the entries of an [`LruCache`], most recently used first.
pub struct Iter<'a, K, V> {
    cache: &'a LruCache<K, V>,
    next: Option<usize>,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        let idx = self.next?;
        let cache = self.cache;
        let node = &cache.nodes[idx];
        self.next = node.next;
        Some((&node.key, &node.value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_cache_is_empty() {
        let mut cache: LruCache<i32, &str> = LruCache::new(3);
        assert!(cache.is_empty());
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.capacity(), 3);
        assert_eq!(cache.get(&1), None);
    }

    #[test]
    fn evicts_least_recently_used_when_full() {
        let mut cache = LruCache::new(2);
        assert_eq!(cache.put(1, "a"), None);
        assert_eq!(cache.put(2, "b"), None);
        assert_eq!(cache.put(3, "c"), Some((1, "a")));
        assert!(!cache.contains(&1));
        assert!(cache.contains(&2));
        assert!(cache.contains(&3));
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn get_refreshes_recency() {
        let mut cache = LruCache::new(2);
        cache.put(1, "a");
        cache.put(2, "b");
        assert_eq!(cache.get(&1), Some(&"a"));
        assert_eq!(cache.put(3, "c"), Some((2, "b")));
        assert_eq!(cache.peek(&1), Some(&"a"));
    }

    #[test]
    fn peek_does_not_refresh_recency() {
        let mut cache = LruCache::new(2);
        cache.put(1, "a");
        cache.put(2, "b");
        assert_eq!(cache.peek(&1), Some(&"a"));
        assert_eq!(cache.put(3, "c"), Some((1, "a")));
    }

    #[test]
    fn updating_existing_key_refreshes_without_evicting() {
        let mut cache = LruCache::new(2);
        cache.put(1, "a");
        cache.put(2, "b");
        assert_eq!(cache.put(1, "z"), None);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.put(3, "c"), Some((2, "b")));
        assert_eq!(cache.get(&1), Some(&"z"));
    }

    #[test]
    fn zero_capacity_hands_back_every_entry() {
        let mut cache = LruCache::new(0);
        assert_eq!(cache.capacity(), 0);
        assert_eq!(cache.put(1, "a"), Some((1, "a")));
        assert!(cache.is_empty());
        assert_eq!(cache.get(&1), None);
    }

    #[test]
    fn length_never_exceeds_capacity() {
        let mut cache = LruCache::new(4);
        for i in 0..100 {
            cache.put(i, i * 2);
            assert!(cache.len() <= 4);
        }
        assert_eq!(cache.len(), 4);
        assert_eq!(cache.get(&99), Some(&198));
        assert_eq!(cache.get(&0), None);
    }

    #[test]
    fn iter_goes_from_most_to_least_recent() {
        let mut cache = LruCache::new(3);
        for i in 1..=3 {
            cache.put(i, i * 10);
        }
        cache.get(&1);
        let order: Vec<i32> = cache.iter().map(|(key, _)| *key).collect();
        assert_eq!(order, [1, 3, 2]);
    }

    #[test]
    fn iter_yields_only_surviving_entries() {
        let mut cache = LruCache::new(2);
        cache.put(1, "a");
        cache.put(2, "b");
        cache.put(3, "c");
        let pairs: Vec<(i32, &str)> = cache.iter().map(|(k, v)| (*k, *v)).collect();
        assert_eq!(pairs, [(3, "c"), (2, "b")]);
    }

    #[test]
    fn iter_is_empty_for_new_cache() {
        let cache: LruCache<i32, i32> = LruCache::new(2);
        assert_eq!(cache.iter().count(), 0);
    }
}
