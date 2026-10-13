//! Binary search tree.

use std::cmp::Ordering;

type Link<K, V> = Option<Box<Node<K, V>>>;

#[derive(Debug)]
struct Node<K, V> {
    key: K,
    value: V,
    left: Link<K, V>,
    right: Link<K, V>,
}

/// An ordered map stored as an unbalanced binary search tree.
#[derive(Debug)]
pub struct BinarySearchTree<K, V> {
    root: Link<K, V>,
    len: usize,
}

/// An in-order iterator over the entries of a [`BinarySearchTree`].
#[derive(Debug)]
pub struct Iter<'a, K, V> {
    stack: Vec<&'a Node<K, V>>,
}

impl<K: Ord, V> BinarySearchTree<K, V> {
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

impl<K, V> Default for BinarySearchTree<K, V> {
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
