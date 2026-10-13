//! Treap.

type Link<K, V> = Option<Box<Node<K, V>>>;

#[derive(Debug)]
struct Node<K, V> {
    key: K,
    value: V,
    priority: u64,
    left: Link<K, V>,
    right: Link<K, V>,
}

/// A small seeded xorshift generator used to draw node priorities.
#[derive(Debug, Clone)]
struct XorShift64 {
    state: u64,
}

/// An ordered map that is a binary search tree on keys and a max-heap on random
/// priorities.
#[derive(Debug)]
pub struct Treap<K, V> {
    root: Link<K, V>,
    len: usize,
    rng: XorShift64,
}

/// An in-order iterator over the entries of a [`Treap`].
#[derive(Debug)]
pub struct Iter<'a, K, V> {
    stack: Vec<&'a Node<K, V>>,
}

impl<K, V> Treap<K, V> {
    /// Creates an empty treap with a fixed default seed.
    pub fn new() -> Self {
        todo!()
    }

    /// Returns the number of entries.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the treap holds no entries.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

impl<K: Ord, V> Treap<K, V> {
    /// Inserts `value` under `key`, returning the previous value if the key existed.
    pub fn insert(&mut self, _key: K, _value: V) -> Option<V> {
        todo!()
    }

    /// Returns a reference to the value stored under `key`.
    pub fn get(&self, _key: &K) -> Option<&V> {
        todo!()
    }

    /// Returns `true` if `key` is present.
    pub fn contains_key(&self, _key: &K) -> bool {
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
}

impl<K, V> Default for Treap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl XorShift64 {
    /// Creates a generator. A zero state would stay zero forever, so it is replaced.
    fn new(_seed: u64) -> Self {
        todo!()
    }

    /// Returns the next pseudo-random value.
    fn next_u64(&mut self) -> u64 {
        todo!()
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
