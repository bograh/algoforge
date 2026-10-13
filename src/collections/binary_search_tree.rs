//! Binary search tree.
//!
//! Each node holds one key and one value. Keys smaller than a node's key are in
//! its left subtree and larger keys are in its right subtree, so an in-order walk
//! visits the entries in ascending key order. Lookups, inserts and removals each
//! follow a single path from the root and cost O(h), where h is the tree height.
//!
//! The tree is not rebalanced. Inserting keys in sorted order produces a chain of
//! height n, so the complexity bounds above degrade to O(n) for such inputs.
//!
//! - `insert`, `get`, `contains_key`, `remove`: O(h)
//! - `min`, `max`: O(h)
//! - `iter`: O(n) total, with an explicit stack and no recursion
//! - Removing a node with two children splits off its in-order successor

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
        Self::default()
    }

    /// Returns the number of entries.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the tree holds no entries.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Inserts `value` under `key`, returning the previous value if the key existed.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let previous = insert_node(&mut self.root, key, value);
        if previous.is_none() {
            self.len += 1;
        }
        previous
    }

    /// Returns a reference to the value stored under `key`.
    pub fn get(&self, key: &K) -> Option<&V> {
        let mut link = &self.root;
        while let Some(node) = link {
            match key.cmp(&node.key) {
                Ordering::Less => link = &node.left,
                Ordering::Greater => link = &node.right,
                Ordering::Equal => return Some(&node.value),
            }
        }
        None
    }

    /// Returns `true` if `key` is present.
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// Returns the entry with the smallest key.
    pub fn min(&self) -> Option<(&K, &V)> {
        let mut node = self.root.as_deref()?;
        while let Some(left) = node.left.as_deref() {
            node = left;
        }
        Some((&node.key, &node.value))
    }

    /// Returns the entry with the largest key.
    pub fn max(&self) -> Option<(&K, &V)> {
        let mut node = self.root.as_deref()?;
        while let Some(right) = node.right.as_deref() {
            node = right;
        }
        Some((&node.key, &node.value))
    }

    /// Removes `key`, returning its value if it was present.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::binary_search_tree::BinarySearchTree;
    ///
    /// let mut tree = BinarySearchTree::new();
    /// tree.insert("k", 7);
    /// assert_eq!(tree.remove(&"k"), Some(7));
    /// assert!(tree.is_empty());
    /// ```
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let removed = remove_node(&mut self.root, key);
        if removed.is_some() {
            self.len -= 1;
        }
        removed
    }

    /// Iterates over the entries in ascending key order.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::binary_search_tree::BinarySearchTree;
    ///
    /// let mut tree = BinarySearchTree::new();
    /// tree.insert(2, "b");
    /// tree.insert(1, "a");
    /// let keys: Vec<i32> = tree.iter().map(|(k, _)| *k).collect();
    /// assert_eq!(keys, [1, 2]);
    /// ```
    pub fn iter(&self) -> Iter<'_, K, V> {
        let mut iter = Iter { stack: Vec::new() };
        iter.push_left_spine(self.root.as_deref());
        iter
    }
}

impl<K, V> Default for BinarySearchTree<K, V> {
    fn default() -> Self {
        Self { root: None, len: 0 }
    }
}

impl<'a, K, V> Iter<'a, K, V> {
    /// Pushes `node` and every left descendant of it onto the stack.
    fn push_left_spine(&mut self, mut node: Option<&'a Node<K, V>>) {
        while let Some(current) = node {
            self.stack.push(current);
            node = current.left.as_deref();
        }
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        self.push_left_spine(node.right.as_deref());
        Some((&node.key, &node.value))
    }
}

/// Inserts into the subtree at `link`, returning the replaced value if the key existed.
fn insert_node<K: Ord, V>(link: &mut Link<K, V>, key: K, value: V) -> Option<V> {
    match link {
        None => {
            *link = Some(Box::new(Node {
                key,
                value,
                left: None,
                right: None,
            }));
            None
        }
        Some(node) => match key.cmp(&node.key) {
            Ordering::Less => insert_node(&mut node.left, key, value),
            Ordering::Greater => insert_node(&mut node.right, key, value),
            Ordering::Equal => Some(std::mem::replace(&mut node.value, value)),
        },
    }
}

/// Removes `key` from the subtree at `link`, returning its value if it was present.
fn remove_node<K: Ord, V>(link: &mut Link<K, V>, key: &K) -> Option<V> {
    let node = link.as_mut()?;
    match key.cmp(&node.key) {
        Ordering::Less => remove_node(&mut node.left, key),
        Ordering::Greater => remove_node(&mut node.right, key),
        Ordering::Equal => {
            let node = link.take()?;
            let Node {
                value, left, right, ..
            } = *node;
            *link = match (left, right) {
                (None, right) => right,
                (left, None) => left,
                (Some(left), Some(right)) => {
                    // Replace the node by its in-order successor, the smallest key on the right.
                    let (mut successor, rest) = split_min(right);
                    successor.left = Some(left);
                    successor.right = rest;
                    Some(successor)
                }
            };
            Some(value)
        }
    }
}

/// Detaches the smallest node of a subtree, returning it and the remaining subtree.
fn split_min<K, V>(mut node: Box<Node<K, V>>) -> (Box<Node<K, V>>, Link<K, V>) {
    match node.left.take() {
        None => {
            let rest = node.right.take();
            (node, rest)
        }
        Some(left) => {
            let (min, rest_left) = split_min(left);
            node.left = rest_left;
            (min, Some(node))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(tree: &BinarySearchTree<i32, i32>) -> Vec<i32> {
        tree.iter().map(|(key, _)| *key).collect()
    }

    fn sample() -> BinarySearchTree<i32, i32> {
        let mut tree = BinarySearchTree::new();
        for key in [50, 30, 70, 20, 40, 60, 80] {
            tree.insert(key, key * 10);
        }
        tree
    }

    #[test]
    fn empty_tree() {
        let mut tree: BinarySearchTree<i32, i32> = BinarySearchTree::default();
        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
        assert_eq!(tree.get(&1), None);
        assert_eq!(tree.remove(&1), None);
        assert!(keys(&tree).is_empty());
    }

    #[test]
    fn insert_replaces_and_returns_old_value() {
        let mut tree = BinarySearchTree::new();
        assert_eq!(tree.insert("a", 1), None);
        assert_eq!(tree.insert("a", 2), Some(1));
        assert_eq!(tree.len(), 1);
        assert_eq!(tree.get(&"a"), Some(&2));
        assert!(tree.contains_key(&"a"));
        assert!(!tree.contains_key(&"b"));
    }

    #[test]
    fn iter_is_in_key_order() {
        let tree = sample();
        assert_eq!(keys(&tree), [20, 30, 40, 50, 60, 70, 80]);
        assert_eq!(tree.len(), 7);
    }

    #[test]
    fn remove_leaf_one_child_and_two_children() {
        let mut tree = sample();
        assert_eq!(tree.remove(&20), Some(200));
        assert_eq!(keys(&tree), [30, 40, 50, 60, 70, 80]);

        assert_eq!(tree.remove(&70), Some(700));
        assert_eq!(keys(&tree), [30, 40, 50, 60, 80]);

        assert_eq!(tree.remove(&30), Some(300));
        assert_eq!(keys(&tree), [40, 50, 60, 80]);

        assert_eq!(tree.remove(&50), Some(500));
        assert_eq!(keys(&tree), [40, 60, 80]);
        assert_eq!(tree.len(), 3);
        assert_eq!(tree.get(&50), None);
        assert_eq!(tree.get(&60), Some(&600));
    }

    #[test]
    fn removing_missing_key_changes_nothing() {
        let mut tree = sample();
        assert_eq!(tree.remove(&99), None);
        assert_eq!(tree.len(), 7);
        assert_eq!(keys(&tree), [20, 30, 40, 50, 60, 70, 80]);
    }

    #[test]
    fn removing_everything_empties_the_tree() {
        let mut tree = sample();
        for key in [50, 20, 80, 30, 40, 60, 70] {
            assert!(tree.remove(&key).is_some());
        }
        assert!(tree.is_empty());
        assert!(keys(&tree).is_empty());
    }

    #[test]
    fn matches_btreemap_under_random_operations() {
        let mut state: u64 = 99;
        let mut tree = BinarySearchTree::new();
        let mut model = std::collections::BTreeMap::new();
        for _ in 0..2000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let key = (state >> 33) % 200;
            let value = (state >> 20) as u32;
            match (state >> 60) % 3 {
                0 => assert_eq!(tree.insert(key, value), model.insert(key, value)),
                1 => assert_eq!(tree.remove(&key), model.remove(&key)),
                _ => assert_eq!(tree.get(&key), model.get(&key)),
            }
            assert_eq!(tree.len(), model.len());
        }
        let ours: Vec<(u64, u32)> = tree.iter().map(|(k, v)| (*k, *v)).collect();
        let theirs: Vec<(u64, u32)> = model.into_iter().collect();
        assert_eq!(ours, theirs);
    }

    #[test]
    fn min_and_max_follow_the_extremes() {
        let empty: BinarySearchTree<i32, i32> = BinarySearchTree::new();
        assert_eq!(empty.min(), None);
        assert_eq!(empty.max(), None);
        let tree = sample();
        assert_eq!(tree.min(), Some((&20, &200)));
        assert_eq!(tree.max(), Some((&80, &800)));
    }
}
