//! Treap.
//!
//! A treap stores each entry as a node with a key, a value and a random priority.
//! Keys obey the binary search tree order, and priorities obey the max-heap order:
//! every parent's priority is at least that of its children. Because the priorities
//! are random and independent of the keys, the shape of the tree is the one a
//! random insertion order would have produced, so the expected depth is O(log n)
//! no matter what order the keys arrive in.
//!
//! Insert places the new node as a leaf and rotates it upwards while its priority
//! beats its parent's. Removal merges the two children of the removed node, which
//! keeps both orders intact. Priorities come from a small xorshift generator, so a
//! fixed seed always yields the same tree for the same sequence of operations.
//!
//! - `insert`, `get`, `contains_key`, `remove`: O(log n) expected
//! - `iter`: O(n) total, with an explicit stack
//! - Space: O(n) for the nodes plus O(log n) expected recursion depth

use std::cmp::Ordering;

type Link<K, V> = Option<Box<Node<K, V>>>;

/// Seed used by [`Treap::new`]. Any non-zero value works.
const DEFAULT_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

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
        Self::with_seed(DEFAULT_SEED)
    }

    /// Creates an empty treap whose priorities come from `seed`. Different seeds give
    /// different shapes for the same keys.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            root: None,
            len: 0,
            rng: XorShift64::new(seed),
        }
    }

    /// Returns the height of the tree, where an empty tree has height 0.
    pub fn height(&self) -> usize {
        link_height(&self.root)
    }

    /// Returns the number of entries.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the treap holds no entries.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<K: Ord, V> Treap<K, V> {
    /// Inserts `value` under `key`, returning the previous value if the key existed.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::treap::Treap;
    ///
    /// let mut treap = Treap::with_seed(1);
    /// assert_eq!(treap.insert("a", 1), None);
    /// assert_eq!(treap.insert("a", 2), Some(1));
    /// ```
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let priority = self.rng.next_u64();
        let (root, previous) = insert_node(self.root.take(), key, value, priority);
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

    /// Iterates over the entries in ascending key order.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::treap::Treap;
    ///
    /// let mut treap = Treap::new();
    /// treap.insert(3, 'c');
    /// treap.insert(1, 'a');
    /// let keys: Vec<i32> = treap.iter().map(|(k, _)| *k).collect();
    /// assert_eq!(keys, [1, 3]);
    /// ```
    pub fn iter(&self) -> Iter<'_, K, V> {
        let mut iter = Iter { stack: Vec::new() };
        iter.push_left_spine(self.root.as_deref());
        iter
    }
}

impl<K, V> Default for Treap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl XorShift64 {
    /// Creates a generator. A zero state would stay zero forever, so it is replaced.
    fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    /// Returns the next pseudo-random value.
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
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

/// Returns the height of a subtree, where an empty subtree has height 0.
fn link_height<K, V>(link: &Link<K, V>) -> usize {
    match link {
        None => 0,
        Some(node) => 1 + link_height(&node.left).max(link_height(&node.right)),
    }
}

/// Rotates `node` to the right, promoting its left child.
fn rotate_right<K, V>(mut node: Box<Node<K, V>>) -> Box<Node<K, V>> {
    let Some(mut pivot) = node.left.take() else {
        return node;
    };
    node.left = pivot.right.take();
    pivot.right = Some(node);
    pivot
}

/// Rotates `node` to the left, promoting its right child.
fn rotate_left<K, V>(mut node: Box<Node<K, V>>) -> Box<Node<K, V>> {
    let Some(mut pivot) = node.right.take() else {
        return node;
    };
    node.right = pivot.left.take();
    pivot.left = Some(node);
    pivot
}

/// Inserts into the subtree at `link` with the given priority. Returns the new
/// subtree root and the replaced value, if any.
fn insert_node<K: Ord, V>(
    link: Link<K, V>,
    key: K,
    value: V,
    priority: u64,
) -> (Box<Node<K, V>>, Option<V>) {
    let Some(mut node) = link else {
        let leaf = Node {
            key,
            value,
            priority,
            left: None,
            right: None,
        };
        return (Box::new(leaf), None);
    };
    let previous = match key.cmp(&node.key) {
        Ordering::Less => {
            let (child, previous) = insert_node(node.left.take(), key, value, priority);
            node.left = Some(child);
            // Rotate up while the child outranks its parent, to keep the heap order.
            if node
                .left
                .as_ref()
                .is_some_and(|c| c.priority > node.priority)
            {
                node = rotate_right(node);
            }
            previous
        }
        Ordering::Greater => {
            let (child, previous) = insert_node(node.right.take(), key, value, priority);
            node.right = Some(child);
            if node
                .right
                .as_ref()
                .is_some_and(|c| c.priority > node.priority)
            {
                node = rotate_left(node);
            }
            previous
        }
        Ordering::Equal => Some(std::mem::replace(&mut node.value, value)),
    };
    (node, previous)
}

/// Removes `key` from the subtree at `link`, returning the new root and the value.
fn remove_node<K: Ord, V>(link: Link<K, V>, key: &K) -> (Link<K, V>, Option<V>) {
    let Some(mut node) = link else {
        return (None, None);
    };
    match key.cmp(&node.key) {
        Ordering::Less => {
            let (left, removed) = remove_node(node.left.take(), key);
            node.left = left;
            (Some(node), removed)
        }
        Ordering::Greater => {
            let (right, removed) = remove_node(node.right.take(), key);
            node.right = right;
            (Some(node), removed)
        }
        Ordering::Equal => {
            let Node {
                value, left, right, ..
            } = *node;
            (merge(left, right), Some(value))
        }
    }
}

/// Joins two subtrees where every key in `left` is smaller than every key in `right`,
/// keeping the heap order on priorities.
fn merge<K, V>(left: Link<K, V>, right: Link<K, V>) -> Link<K, V> {
    match (left, right) {
        (None, right) => right,
        (left, None) => left,
        (Some(mut l), Some(mut r)) => {
            if l.priority > r.priority {
                l.right = merge(l.right.take(), Some(r));
                Some(l)
            } else {
                r.left = merge(Some(l), r.left.take());
                Some(r)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(treap: &Treap<i32, i32>) -> Vec<i32> {
        treap.iter().map(|(key, _)| *key).collect()
    }

    fn child_ok<K, V>(child: &Link<K, V>, parent: u64) -> bool {
        match child {
            Some(node) => node.priority <= parent,
            None => true,
        }
    }

    fn heap_ordered<K, V>(link: &Link<K, V>) -> bool {
        match link {
            None => true,
            Some(node) => {
                child_ok(&node.left, node.priority)
                    && child_ok(&node.right, node.priority)
                    && heap_ordered(&node.left)
                    && heap_ordered(&node.right)
            }
        }
    }

    #[test]
    fn empty_treap() {
        let mut treap: Treap<i32, i32> = Treap::default();
        assert!(treap.is_empty());
        assert_eq!(treap.len(), 0);
        assert_eq!(treap.get(&1), None);
        assert_eq!(treap.remove(&1), None);
        assert!(keys(&treap).is_empty());
    }

    #[test]
    fn insert_replaces_and_returns_old_value() {
        let mut treap = Treap::new();
        assert_eq!(treap.insert("a", 1), None);
        assert_eq!(treap.insert("a", 2), Some(1));
        assert_eq!(treap.len(), 1);
        assert_eq!(treap.get(&"a"), Some(&2));
        assert!(treap.contains_key(&"a"));
        assert!(!treap.contains_key(&"b"));
    }

    #[test]
    fn iter_is_sorted_for_shuffled_keys() {
        let mut treap = Treap::new();
        for key in [5, 1, 9, 3, 7, 2, 8, 4, 6, 0] {
            treap.insert(key, key * 2);
        }
        assert_eq!(keys(&treap), (0..10).collect::<Vec<_>>());
        assert_eq!(treap.len(), 10);
        assert_eq!(treap.get(&7), Some(&14));
    }

    #[test]
    fn removing_each_kind_of_node_keeps_the_rest() {
        let mut treap = Treap::new();
        for key in [50, 30, 70, 20, 40, 60, 80] {
            treap.insert(key, key * 10);
        }
        assert_eq!(treap.remove(&20), Some(200));
        assert_eq!(treap.remove(&70), Some(700));
        assert_eq!(treap.remove(&50), Some(500));
        assert_eq!(keys(&treap), [30, 40, 60, 80]);
        assert_eq!(treap.remove(&99), None);
        assert_eq!(treap.len(), 4);
        assert!(heap_ordered(&treap.root));
    }

    #[test]
    fn removal_keeps_order_and_heap_property() {
        let mut treap = Treap::new();
        for key in 0..50 {
            treap.insert(key, key);
        }
        for key in (0..50).filter(|key| key % 3 == 0) {
            assert_eq!(treap.remove(&key), Some(key));
        }
        assert!(heap_ordered(&treap.root));
        let expected: Vec<i32> = (0..50).filter(|key| key % 3 != 0).collect();
        assert_eq!(keys(&treap), expected);
        assert_eq!(treap.len(), expected.len());
    }

    #[test]
    fn sorted_input_is_handled() {
        let mut treap = Treap::new();
        for key in 0..500 {
            treap.insert(key, key);
        }
        assert!(heap_ordered(&treap.root));
        assert_eq!(keys(&treap), (0..500).collect::<Vec<_>>());
    }

    #[test]
    fn matches_btreemap_under_random_operations() {
        let mut state: u64 = 11;
        let mut treap = Treap::new();
        let mut model = std::collections::BTreeMap::new();
        for _ in 0..2000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let key = (state >> 33) % 150;
            let value = (state >> 20) as u32;
            match (state >> 60) % 3 {
                0 => assert_eq!(treap.remove(&key), model.remove(&key)),
                1 => assert_eq!(treap.insert(key, value), model.insert(key, value)),
                _ => assert_eq!(treap.get(&key), model.get(&key)),
            }
            assert_eq!(treap.len(), model.len());
        }
        assert!(heap_ordered(&treap.root));
        let ours: Vec<(u64, u32)> = treap.iter().map(|(k, v)| (*k, *v)).collect();
        let theirs: Vec<(u64, u32)> = model.into_iter().collect();
        assert_eq!(ours, theirs);
    }

    #[test]
    fn height_of_empty_and_sorted_trees() {
        let empty: Treap<i32, i32> = Treap::new();
        assert_eq!(empty.height(), 0);
        let mut treap = Treap::with_seed(12345);
        for key in 0..1000 {
            treap.insert(key, key);
        }
        // A random-priority tree of 1000 keys has expected height near 14, so 60 is a
        // generous bound that still rules out a degenerate chain.
        assert!(treap.height() < 60, "height was {}", treap.height());
    }

    #[test]
    fn same_seed_gives_the_same_shape() {
        let build = |seed: u64| {
            let mut treap = Treap::with_seed(seed);
            for key in 0..100 {
                treap.insert(key, key);
            }
            treap.height()
        };
        assert_eq!(build(7), build(7));
    }
}
