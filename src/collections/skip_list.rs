//! Skip list.

/// Maximum number of levels a node can be linked on.
const MAX_LEVEL: usize = 16;
/// Index of the sentinel head node, which is always the first arena slot.
const HEAD: usize = 0;
/// Seed used by `new`. Any non-zero value works; this one is fixed so builds repeat.
const DEFAULT_SEED: u64 = 0x2545_F491_4F6C_DD1D;

/// A small xorshift64 generator that picks node heights.
struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(_seed: u64) -> Self {
        todo!()
    }

    fn next_u64(&mut self) -> u64 {
        todo!()
    }
}

struct Node<K, V> {
    key: Option<K>,
    value: Option<V>,
    forward: Vec<Option<usize>>,
}

/// An ordered map backed by a skip list.
pub struct SkipList<K, V> {
    nodes: Vec<Node<K, V>>,
    free: Vec<usize>,
    height: usize,
    len: usize,
    rng: XorShift64,
}

impl<K: Ord, V> SkipList<K, V> {
    /// Creates an empty skip list.
    pub fn new() -> Self {
        todo!()
    }

    /// Creates an empty skip list whose node heights come from `seed`.
    pub fn with_seed(_seed: u64) -> Self {
        todo!()
    }

    /// Inserts `value` under `key`, returning the previous value if the key was present.
    pub fn insert(&mut self, _key: K, _value: V) -> Option<V> {
        todo!()
    }

    /// Returns a reference to the value stored under `key`.
    pub fn get(&self, _key: &K) -> Option<&V> {
        todo!()
    }

    /// Removes `key`, returning its value if it was present.
    pub fn remove(&mut self, _key: &K) -> Option<V> {
        todo!()
    }

    /// Iterates over the entries in ascending key order.
    pub fn iter(&self) -> Iter<'_, K, V> {
        todo!()
    }

    /// Returns the number of entries in the list.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the list holds no entries.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

impl<K: Ord, V> Default for SkipList<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

/// An in-order iterator over the entries of a [`SkipList`].
pub struct Iter<'a, K, V> {
    list: &'a SkipList<K, V>,
    cursor: Option<usize>,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
