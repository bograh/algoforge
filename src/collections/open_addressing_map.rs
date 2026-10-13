//! Hash map with open addressing and linear probing.
//!
//! Entries live directly in one `Vec` of slots. A key hashes to a home slot, and
//! lookups walk forward one slot at a time until they find the key or an empty
//! slot. Removing an entry leaves a tombstone, so probe runs that pass through it
//! still reach the entries after it. Tombstones count towards the load factor,
//! which is kept at or below 3/4, so an empty slot always exists and probes end.
//!
//! - get, insert, remove, get_mut and contains_key: O(1) expected time with a
//!   well-distributed hash
//! - Worst case: O(n) when many keys land in the same probe run
//! - Space: O(n), with at least four slots for every three entries
//! - Hashing uses the standard library's `DefaultHasher` with fixed keys, so it
//!   offers no protection against adversarial keys that all collide

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Smallest slot count, so that tiny maps do not reallocate on every insert.
const MIN_SLOTS: usize = 8;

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
///
/// `used` counts live entries plus tombstones. Keeping it at or below three
/// quarters of the slot count guarantees that an empty slot always exists, so
/// every probe sequence terminates.
///
/// # Examples
///
/// ```
/// use algoforge::collections::open_addressing_map::OpenAddressingMap;
///
/// let mut map = OpenAddressingMap::new();
/// assert_eq!(map.insert("apples", 3), None);
/// assert_eq!(map.insert("apples", 5), Some(3));
/// assert_eq!(map.get(&"apples"), Some(&5));
/// assert_eq!(map.remove(&"apples"), Some(5));
/// assert!(map.is_empty());
/// ```
#[derive(Debug)]
pub struct OpenAddressingMap<K, V> {
    slots: Vec<Slot<K, V>>,
    len: usize,
    used: usize,
}

impl<K: Hash + Eq, V> OpenAddressingMap<K, V> {
    /// Creates an empty map.
    pub fn new() -> Self {
        Self::with_capacity(0)
    }

    /// Creates an empty map that can hold `capacity` entries before it grows.
    pub fn with_capacity(capacity: usize) -> Self {
        let slots = (capacity.saturating_mul(4) / 3 + 1).max(MIN_SLOTS);
        Self {
            slots: empty_slots(slots),
            len: 0,
            used: 0,
        }
    }

    /// Inserts `key` with `value`, returning the value it replaced, if any.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::open_addressing_map::OpenAddressingMap;
    ///
    /// let mut map = OpenAddressingMap::new();
    /// assert_eq!(map.insert(1, "one"), None);
    /// assert_eq!(map.insert(1, "uno"), Some("one"));
    /// assert_eq!(map.len(), 1);
    /// ```
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(idx) = self.find(&key) {
            if let Slot::Full { value: current, .. } = &mut self.slots[idx] {
                return Some(std::mem::replace(current, value));
            }
        }
        if (self.used + 1) * 4 > self.slots.len() * 3 {
            self.grow();
        }
        let idx = self.free_slot(&key);
        if matches!(self.slots[idx], Slot::Empty) {
            self.used += 1;
        }
        self.slots[idx] = Slot::Full { key, value };
        self.len += 1;
        None
    }

    /// Returns a reference to the value stored under `key`.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::open_addressing_map::OpenAddressingMap;
    ///
    /// let mut map = OpenAddressingMap::new();
    /// map.insert("x", 10);
    /// assert_eq!(map.get(&"x"), Some(&10));
    /// assert_eq!(map.get(&"y"), None);
    /// ```
    pub fn get(&self, key: &K) -> Option<&V> {
        let idx = self.find(key)?;
        match &self.slots[idx] {
            Slot::Full { value, .. } => Some(value),
            Slot::Empty | Slot::Deleted => None,
        }
    }

    /// Returns a mutable reference to the value stored under `key`.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let idx = self.find(key)?;
        match &mut self.slots[idx] {
            Slot::Full { value, .. } => Some(value),
            Slot::Empty | Slot::Deleted => None,
        }
    }

    /// Removes `key`, returning its value if it was present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = self.find(key)?;
        self.len -= 1;
        match std::mem::replace(&mut self.slots[idx], Slot::Deleted) {
            Slot::Full { value, .. } => Some(value),
            Slot::Empty | Slot::Deleted => None,
        }
    }

    /// Returns `true` if `key` is present.
    pub fn contains_key(&self, key: &K) -> bool {
        self.find(key).is_some()
    }

    /// Returns the number of entries in the map.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the map holds no entries.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Iterates over the entries in no particular order.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::open_addressing_map::OpenAddressingMap;
    ///
    /// let mut map = OpenAddressingMap::new();
    /// for n in 1..=4 {
    ///     map.insert(n, n * n);
    /// }
    /// map.remove(&2);
    /// let total: i32 = map.iter().map(|(_, v)| *v).sum();
    /// assert_eq!(total, 1 + 9 + 16);
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().filter_map(|slot| match slot {
            Slot::Full { key, value } => Some((key, value)),
            Slot::Empty | Slot::Deleted => None,
        })
    }

    /// Returns the slot index holding `key`, following the probe path from its home slot.
    fn find(&self, key: &K) -> Option<usize> {
        let mut idx = self.home(key);
        loop {
            match &self.slots[idx] {
                Slot::Empty => return None,
                Slot::Full { key: stored, .. } if stored == key => return Some(idx),
                Slot::Full { .. } | Slot::Deleted => {}
            }
            idx = (idx + 1) % self.slots.len();
        }
    }

    /// Returns the first slot on the probe path of `key` that can take a new entry.
    fn free_slot(&self, key: &K) -> usize {
        let mut idx = self.home(key);
        while matches!(self.slots[idx], Slot::Full { .. }) {
            idx = (idx + 1) % self.slots.len();
        }
        idx
    }

    fn home(&self, key: &K) -> usize {
        (hash_of(key) % self.slots.len() as u64) as usize
    }

    /// Rebuilds the table, dropping tombstones and doubling only when entries need room.
    fn grow(&mut self) {
        let slots = self.slots.len();
        let new_len = if (self.len + 1) * 2 > slots {
            slots * 2
        } else {
            slots
        };
        self.rehash(new_len);
    }

    /// Moves every live entry into a fresh table of `new_len` slots, dropping tombstones.
    fn rehash(&mut self, new_len: usize) {
        let old = std::mem::replace(&mut self.slots, empty_slots(new_len));
        self.used = 0;
        for slot in old {
            if let Slot::Full { key, value } = slot {
                let idx = self.free_slot(&key);
                self.slots[idx] = Slot::Full { key, value };
                self.used += 1;
            }
        }
    }
}

impl<K: Hash + Eq, V> Default for OpenAddressingMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

fn empty_slots<K, V>(count: usize) -> Vec<Slot<K, V>> {
    (0..count).map(|_| Slot::Empty).collect()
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
        let map: OpenAddressingMap<&str, i32> = OpenAddressingMap::new();
        assert!(map.is_empty());
        assert_eq!(map.len(), 0);
        assert_eq!(map.get(&"missing"), None);
    }

    #[test]
    fn insert_returns_the_replaced_value() {
        let mut map = OpenAddressingMap::new();
        assert_eq!(map.insert("a", 1), None);
        assert_eq!(map.insert("a", 2), Some(1));
        assert_eq!(map.get(&"a"), Some(&2));
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn remove_clears_only_its_key() {
        let mut map = OpenAddressingMap::new();
        map.insert(1, "one");
        map.insert(2, "two");
        assert_eq!(map.remove(&1), Some("one"));
        assert_eq!(map.remove(&1), None);
        assert!(!map.contains_key(&1));
        assert_eq!(map.get(&2), Some(&"two"));
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn get_mut_edits_in_place() {
        let mut map = OpenAddressingMap::new();
        map.insert("count", 0);
        if let Some(count) = map.get_mut(&"count") {
            *count += 5;
        }
        assert_eq!(map.get(&"count"), Some(&5));
    }

    #[test]
    fn probing_survives_removals_and_growth() {
        let mut map = OpenAddressingMap::new();
        for key in 0..200 {
            map.insert(key, key * 3);
        }
        for key in (0..200).step_by(2) {
            assert_eq!(map.remove(&key), Some(key * 3));
        }
        for key in 0..200 {
            if key % 2 == 0 {
                assert_eq!(map.get(&key), None);
            } else {
                assert_eq!(map.get(&key), Some(&(key * 3)));
            }
        }
        assert_eq!(map.len(), 100);
        map.insert(0, 7);
        assert_eq!(map.get(&0), Some(&7));
    }

    #[test]
    fn matches_std_hash_map_on_random_operations() {
        let mut map = OpenAddressingMap::new();
        let mut reference = HashMap::new();
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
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
    fn iter_yields_every_live_entry_once() {
        let mut map = OpenAddressingMap::new();
        for key in 1..=20 {
            map.insert(key, key * key);
        }
        map.remove(&5);
        let mut pairs: Vec<(i32, i32)> = map.iter().map(|(k, v)| (*k, *v)).collect();
        pairs.sort();
        assert_eq!(pairs.len(), 19);
        assert!(pairs.iter().all(|&(k, v)| v == k * k));
        assert!(!pairs.iter().any(|&(k, _)| k == 5));
    }

    #[test]
    fn churn_does_not_grow_the_table() {
        let mut map = OpenAddressingMap::new();
        for key in 0..10_000 {
            map.insert(key, key);
            map.remove(&key);
        }
        assert!(map.is_empty());
        assert!(map.slots.len() <= 16);
    }
}
