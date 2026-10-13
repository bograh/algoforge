//! AVL tree.
//!
//! An AVL tree is a binary search tree in which the heights of the two subtrees
//! of any node differ by at most one. Each node stores its own height, so the
//! balance of a node is known without walking its subtrees. After an insert or a
//! removal, the operation walks back up the search path and recomputes heights.
//! Any node whose balance factor reaches +2 or -2 is repaired with one rotation
//! (left-left or right-right) or two (left-right or right-left).
//!
//! Because of the balance rule, a tree with n entries has height at most about
//! 1.44 log2(n), which keeps every operation logarithmic even for sorted input.
//!
//! - `insert`, `get`, `contains_key`, `remove`: O(log n)
//! - `iter`: O(n) total, with an explicit stack
//! - Space: O(n) for the nodes plus O(log n) recursion depth

use std::cmp::Ordering;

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

    /// Returns the height of the tree, where an empty tree has height 0.
    pub fn height(&self) -> usize {
        node_height(&self.root)
    }

    /// Inserts `value` under `key`, returning the previous value if the key existed.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::avl_tree::AvlTree;
    ///
    /// let mut tree = AvlTree::new();
    /// for key in 1..=7 {
    ///     tree.insert(key, ());
    /// }
    /// // Sorted inserts would give a chain of height 7; rebalancing keeps it at 3.
    /// assert_eq!(tree.height(), 3);
    /// ```
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (root, previous) = insert_node(self.root.take(), key, value);
        self.root = Some(root);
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

    /// Removes `key`, returning its value if it was present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (root, removed) = remove_node(self.root.take(), key);
        self.root = root;
        if removed.is_some() {
            self.len -= 1;
        }
        removed
    }

    /// Returns `true` if every stored height matches its subtree and no node's two
    /// subtrees differ in height by more than one. Intended for checks and tests.
    pub fn is_balanced(&self) -> bool {
        balanced_height(&self.root).is_some()
    }

    /// Iterates over the entries in ascending key order.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::avl_tree::AvlTree;
    ///
    /// let mut tree = AvlTree::new();
    /// tree.insert(2, 'b');
    /// tree.insert(1, 'a');
    /// let keys: Vec<i32> = tree.iter().map(|(k, _)| *k).collect();
    /// assert_eq!(keys, [1, 2]);
    /// ```
    pub fn iter(&self) -> Iter<'_, K, V> {
        let mut iter = Iter { stack: Vec::new() };
        iter.push_left_spine(self.root.as_deref());
        iter
    }
}

impl<K, V> Default for AvlTree<K, V> {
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

/// Returns the height of a subtree if it satisfies the AVL invariants, else `None`.
fn balanced_height<K, V>(link: &Link<K, V>) -> Option<usize> {
    match link {
        None => Some(0),
        Some(node) => {
            let left = balanced_height(&node.left)?;
            let right = balanced_height(&node.right)?;
            let height = 1 + left.max(right);
            (left.abs_diff(right) <= 1 && node.height == height).then_some(height)
        }
    }
}

/// Returns the height of a subtree, where an empty subtree has height 0.
fn node_height<K, V>(link: &Link<K, V>) -> usize {
    link.as_ref().map_or(0, |node| node.height)
}

/// Recomputes a node's height from its children.
fn update_height<K, V>(node: &mut Node<K, V>) {
    node.height = 1 + node_height(&node.left).max(node_height(&node.right));
}

/// Left-subtree height minus right-subtree height. Values outside -1..=1 need a rotation.
fn balance_factor<K, V>(node: &Node<K, V>) -> isize {
    node_height(&node.left) as isize - node_height(&node.right) as isize
}

/// Rotates `node` to the right, promoting its left child. Returns the new subtree root.
fn rotate_right<K, V>(mut node: Box<Node<K, V>>) -> Box<Node<K, V>> {
    let Some(mut pivot) = node.left.take() else {
        return node;
    };
    node.left = pivot.right.take();
    update_height(&mut node);
    pivot.right = Some(node);
    update_height(&mut pivot);
    pivot
}

/// Rotates `node` to the left, promoting its right child. Returns the new subtree root.
fn rotate_left<K, V>(mut node: Box<Node<K, V>>) -> Box<Node<K, V>> {
    let Some(mut pivot) = node.right.take() else {
        return node;
    };
    node.right = pivot.left.take();
    update_height(&mut node);
    pivot.left = Some(node);
    update_height(&mut pivot);
    pivot
}

/// Refreshes the height of `node` and applies the rotations needed to restore the
/// balance rule. Returns the root of the rebalanced subtree.
fn rebalance<K, V>(mut node: Box<Node<K, V>>) -> Box<Node<K, V>> {
    update_height(&mut node);
    let balance = balance_factor(&node);
    if balance > 1 {
        if let Some(left) = node.left.take() {
            // A left-right case needs the left child rotated first.
            node.left = Some(if balance_factor(&left) < 0 {
                rotate_left(left)
            } else {
                left
            });
        }
        rotate_right(node)
    } else if balance < -1 {
        if let Some(right) = node.right.take() {
            // A right-left case needs the right child rotated first.
            node.right = Some(if balance_factor(&right) > 0 {
                rotate_right(right)
            } else {
                right
            });
        }
        rotate_left(node)
    } else {
        node
    }
}

/// Inserts into the subtree at `link`. Returns the new subtree root and the value
/// that was replaced, if any.
fn insert_node<K: Ord, V>(link: Link<K, V>, key: K, value: V) -> (Box<Node<K, V>>, Option<V>) {
    let Some(mut node) = link else {
        let leaf = Node {
            key,
            value,
            height: 1,
            left: None,
            right: None,
        };
        return (Box::new(leaf), None);
    };
    let previous = match key.cmp(&node.key) {
        Ordering::Less => {
            let (left, previous) = insert_node(node.left.take(), key, value);
            node.left = Some(left);
            previous
        }
        Ordering::Greater => {
            let (right, previous) = insert_node(node.right.take(), key, value);
            node.right = Some(right);
            previous
        }
        Ordering::Equal => Some(std::mem::replace(&mut node.value, value)),
    };
    (rebalance(node), previous)
}

/// Removes `key` from the subtree at `link`. Returns the new subtree root and the
/// removed value, if any.
fn remove_node<K: Ord, V>(link: Link<K, V>, key: &K) -> (Link<K, V>, Option<V>) {
    let Some(mut node) = link else {
        return (None, None);
    };
    match key.cmp(&node.key) {
        Ordering::Less => {
            let (left, removed) = remove_node(node.left.take(), key);
            node.left = left;
            (Some(rebalance(node)), removed)
        }
        Ordering::Greater => {
            let (right, removed) = remove_node(node.right.take(), key);
            node.right = right;
            (Some(rebalance(node)), removed)
        }
        Ordering::Equal => {
            let Node {
                value, left, right, ..
            } = *node;
            let subtree = match (left, right) {
                (None, right) => right,
                (left, None) => left,
                (Some(left), Some(right)) => {
                    // Replace the node by its in-order successor, the smallest key on the right.
                    let (mut successor, rest) = split_min(right);
                    successor.left = Some(left);
                    successor.right = rest;
                    Some(rebalance(successor))
                }
            };
            (subtree, Some(value))
        }
    }
}

/// Detaches the smallest node of a subtree. Returns it and the rebalanced remainder.
fn split_min<K, V>(mut node: Box<Node<K, V>>) -> (Box<Node<K, V>>, Link<K, V>) {
    match node.left.take() {
        None => {
            let rest = node.right.take();
            (node, rest)
        }
        Some(left) => {
            let (min, rest_left) = split_min(left);
            node.left = rest_left;
            (min, Some(rebalance(node)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(tree: &AvlTree<i32, i32>) -> Vec<i32> {
        tree.iter().map(|(key, _)| *key).collect()
    }

    #[test]
    fn empty_tree() {
        let mut tree: AvlTree<i32, i32> = AvlTree::default();
        assert!(tree.is_empty());
        assert_eq!(tree.height(), 0);
        assert_eq!(tree.get(&1), None);
        assert_eq!(tree.remove(&1), None);
        assert!(keys(&tree).is_empty());
    }

    #[test]
    fn insert_replaces_and_returns_old_value() {
        let mut tree = AvlTree::new();
        assert_eq!(tree.insert(1, "one"), None);
        assert_eq!(tree.insert(1, "uno"), Some("one"));
        assert_eq!(tree.len(), 1);
        assert_eq!(tree.get(&1), Some(&"uno"));
        assert!(tree.contains_key(&1));
    }

    #[test]
    fn left_left_case_rotates_right() {
        let mut tree = AvlTree::new();
        for key in [3, 2, 1] {
            tree.insert(key, key);
        }
        assert_eq!(tree.height(), 2);
        assert_eq!(keys(&tree), [1, 2, 3]);
    }

    #[test]
    fn right_right_case_rotates_left() {
        let mut tree = AvlTree::new();
        for key in [1, 2, 3] {
            tree.insert(key, key);
        }
        assert_eq!(tree.height(), 2);
        assert_eq!(keys(&tree), [1, 2, 3]);
    }

    #[test]
    fn left_right_and_right_left_cases_use_double_rotations() {
        let mut tree = AvlTree::new();
        for key in [3, 1, 2] {
            tree.insert(key, key);
        }
        assert_eq!(tree.height(), 2);
        assert_eq!(keys(&tree), [1, 2, 3]);

        let mut tree = AvlTree::new();
        for key in [1, 3, 2] {
            tree.insert(key, key);
        }
        assert_eq!(tree.height(), 2);
        assert_eq!(keys(&tree), [1, 2, 3]);
    }

    #[test]
    fn sorted_input_stays_logarithmic() {
        let mut tree = AvlTree::new();
        for key in 0..1000 {
            tree.insert(key, key);
        }
        assert_eq!(tree.len(), 1000);
        // An AVL tree of 1000 nodes has height at most about 1.44 * log2(1002) = 14.4.
        assert!(tree.height() <= 15, "height was {}", tree.height());
        assert_eq!(tree.get(&777), Some(&777));
    }

    #[test]
    fn removals_rebalance_and_keep_order() {
        let mut tree = AvlTree::new();
        for key in 0..100 {
            tree.insert(key, key);
        }
        for key in (0..100).step_by(2) {
            assert_eq!(tree.remove(&key), Some(key));
        }
        assert_eq!(tree.len(), 50);
        assert_eq!(keys(&tree), (1..100).step_by(2).collect::<Vec<_>>());
        assert!(tree.height() <= 9, "height was {}", tree.height());
        assert_eq!(tree.remove(&0), None);
    }

    #[test]
    fn matches_btreemap_under_random_operations() {
        let mut state: u64 = 5;
        let mut tree = AvlTree::new();
        let mut model = std::collections::BTreeMap::new();
        for _ in 0..2000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let key = (state >> 33) % 300;
            let value = (state >> 20) as u32;
            if (state >> 60) % 3 == 0 {
                assert_eq!(tree.remove(&key), model.remove(&key));
            } else {
                assert_eq!(tree.insert(key, value), model.insert(key, value));
            }
            assert_eq!(tree.len(), model.len());
            assert_eq!(tree.get(&key), model.get(&key));
        }
        let ours: Vec<(u64, u32)> = tree.iter().map(|(k, v)| (*k, *v)).collect();
        let theirs: Vec<(u64, u32)> = model.into_iter().collect();
        assert_eq!(ours, theirs);
    }

    #[test]
    fn is_balanced_holds_after_mixed_operations() {
        let mut tree = AvlTree::new();
        assert!(tree.is_balanced());
        for key in 0..300 {
            tree.insert((key * 37) % 300, key);
            assert!(tree.is_balanced());
        }
        for key in (0..300).step_by(3) {
            tree.remove(&key);
            assert!(tree.is_balanced());
        }
    }
}
