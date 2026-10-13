//! AVL tree.

type Link<K, V> = Option<Box<Node<K, V>>>;

#[derive(Debug)]
struct Node<K, V> {
    key: K,
    value: V,
    height: usize,
    left: Link<K, V>,
    right: Link<K, V>,
}

/// An ordered map that keeps its tree height logarithmic by rebalancing after
/// every insert and removal.
#[derive(Debug)]
pub struct AvlTree<K, V> {
    root: Link<K, V>,
    len: usize,
}

/// An in-order iterator over the entries of an [`AvlTree`].
#[derive(Debug)]
pub struct Iter<'a, K, V> {
    stack: Vec<&'a Node<K, V>>,
}

impl<K: Ord, V> AvlTree<K, V> {
    /// Creates an empty tree.
    pub fn new() -> Self {
        todo!()
    }

    /// Returns the number of entries.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the tree holds no entries.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Returns the height of the tree, where an empty tree has height 0.
    pub fn height(&self) -> usize {
        todo!()
    }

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

impl<K, V> Default for AvlTree<K, V> {
    fn default() -> Self {
        Self { root: None, len: 0 }
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
