//! Hash map with open addressing and linear probing.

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

    /// Doubles the slot count and rehashes every live entry into it.
    fn grow(&mut self) {
        let new_len = self.slots.len() * 2;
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
