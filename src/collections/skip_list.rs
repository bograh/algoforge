//! Skip list.
//!
//! A skip list keeps keys in a sorted linked list and adds express lanes. Each
//! node is linked on a random number of levels, and every level above skips
//! over roughly half of the nodes beneath it. A search starts on the top level
//! and drops down whenever the next key overshoots, which gives logarithmic
//! search without the rotations a balanced tree needs.
//!
//! Nodes live in a `Vec` arena and refer to each other by index, so the code
//! uses no unsafe. Removed slots go on a free list and are reused. Node heights
//! come from a seeded xorshift64 generator, so a seed and a sequence of
//! operations always build the same structure.
//!
//! - Get, insert and remove: O(log n) expected, O(n) worst case
//! - Iteration: O(n) in total, walking the bottom level
//! - Space: O(n) expected links, about two per node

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
    fn new(seed: u64) -> Self {
        // An all-zero state would stay zero forever, so map that seed to a fixed one.
        let state = if seed == 0 { DEFAULT_SEED } else { seed };
        Self { state }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
}

struct Node<K, V> {
    key: Option<K>,
    value: Option<V>,
    forward: Vec<Option<usize>>,
}

/// An ordered map backed by a skip list.
///
/// # Examples
///
/// ```
/// use algoforge::collections::skip_list::SkipList;
///
/// let mut scores = SkipList::new();
/// scores.insert("bob", 7);
/// scores.insert("alice", 9);
/// assert_eq!(scores.get(&"alice"), Some(&9));
/// let names: Vec<&str> = scores.iter().map(|(name, _)| *name).collect();
/// assert_eq!(names, ["alice", "bob"]);
/// ```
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
        Self::with_seed(DEFAULT_SEED)
    }

    /// Creates an empty skip list whose node heights come from `seed`.
    pub fn with_seed(seed: u64) -> Self {
        let head = Node {
            key: None,
            value: None,
            forward: vec![None; MAX_LEVEL],
        };
        Self {
            nodes: vec![head],
            free: Vec::new(),
            height: 1,
            len: 0,
            rng: XorShift64::new(seed),
        }
    }

    /// Inserts `value` under `key`, returning the previous value if the key was present.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::skip_list::SkipList;
    ///
    /// let mut list = SkipList::new();
    /// assert_eq!(list.insert(1, "one"), None);
    /// assert_eq!(list.insert(1, "uno"), Some("one"));
    /// assert_eq!(list.get(&1), Some(&"uno"));
    /// ```
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let update = self.predecessors(&key);
        if let Some(idx) = self.nodes[update[0]].forward[0] {
            if self.nodes[idx].key.as_ref() == Some(&key) {
                return self.nodes[idx].value.replace(value);
            }
        }

        let height = self.random_height();
        self.height = self.height.max(height);
        let node = Node {
            key: Some(key),
            value: Some(value),
            forward: vec![None; height],
        };
        let idx = self.alloc(node);
        for (level, &prev) in update.iter().enumerate().take(height) {
            let next = self.nodes[prev].forward[level];
            self.nodes[idx].forward[level] = next;
            self.nodes[prev].forward[level] = Some(idx);
        }
        self.len += 1;
        None
    }

    /// Returns a reference to the value stored under `key`.
    pub fn get(&self, key: &K) -> Option<&V> {
        let idx = self.find(key)?;
        self.nodes[idx].value.as_ref()
    }

    /// Returns a mutable reference to the value stored under `key`.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let idx = self.find(key)?;
        self.nodes[idx].value.as_mut()
    }

    /// Returns `true` if `key` is present.
    pub fn contains_key(&self, key: &K) -> bool {
        self.find(key).is_some()
    }

    /// Removes `key`, returning its value if it was present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let update = self.predecessors(key);
        let idx = self.nodes[update[0]].forward[0]?;
        if self.nodes[idx].key.as_ref() != Some(key) {
            return None;
        }
        let height = self.nodes[idx].forward.len();
        for (level, &prev) in update.iter().enumerate().take(height) {
            let next = self.nodes[idx].forward[level];
            self.nodes[prev].forward[level] = next;
        }
        let value = self.nodes[idx].value.take();
        self.nodes[idx].key = None;
        self.nodes[idx].forward.clear();
        self.free.push(idx);
        self.len -= 1;
        while self.height > 1 && self.nodes[HEAD].forward[self.height - 1].is_none() {
            self.height -= 1;
        }
        value
    }

    /// Iterates over the entries in ascending key order.
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter {
            list: self,
            cursor: self.nodes[HEAD].forward[0],
        }
    }

    /// Returns the number of entries in the list.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the list holds no entries.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the arena index of the node holding `key`, if there is one.
    fn find(&self, key: &K) -> Option<usize> {
        let update = self.predecessors(key);
        let idx = self.nodes[update[0]].forward[0]?;
        (self.nodes[idx].key.as_ref() == Some(key)).then_some(idx)
    }

    /// For each level, returns the last node whose key is smaller than `key`.
    fn predecessors(&self, key: &K) -> [usize; MAX_LEVEL] {
        let mut update = [HEAD; MAX_LEVEL];
        let mut current = HEAD;
        for level in (0..self.height).rev() {
            while let Some(next) = self.nodes[current].forward[level] {
                match self.nodes[next].key.as_ref() {
                    Some(next_key) if next_key < key => current = next,
                    _ => break,
                }
            }
            update[level] = current;
        }
        update
    }

    /// Picks a height in `1..=MAX_LEVEL`, adding each level with probability one half.
    fn random_height(&mut self) -> usize {
        let mut height = 1;
        while height < MAX_LEVEL && (self.rng.next_u64() & 1) == 0 {
            height += 1;
        }
        height
    }

    /// Stores `node` in a free slot if one exists, otherwise appends it to the arena.
    fn alloc(&mut self, node: Node<K, V>) -> usize {
        if let Some(idx) = self.free.pop() {
            self.nodes[idx] = node;
            idx
        } else {
            self.nodes.push(node);
            self.nodes.len() - 1
        }
    }
}

impl<K: Ord, V> Default for SkipList<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> FromIterator<(K, V)> for SkipList<K, V> {
    /// Builds a list from pairs. A later pair with the same key replaces the earlier value.
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut list = Self::new();
        for (key, value) in iter {
            list.insert(key, value);
        }
        list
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
        let idx = self.cursor?;
        let list = self.list;
        let node = &list.nodes[idx];
        self.cursor = node.forward[0];
        Some((node.key.as_ref()?, node.value.as_ref()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn new_list_is_empty() {
        let list: SkipList<i32, i32> = SkipList::new();
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert_eq!(list.get(&1), None);
        assert_eq!(list.iter().count(), 0);
    }

    #[test]
    fn insert_and_get_overwrites_existing_keys() {
        let mut list = SkipList::new();
        assert_eq!(list.insert("a", 1), None);
        assert_eq!(list.insert("b", 2), None);
        assert_eq!(list.insert("a", 10), Some(1));
        assert_eq!(list.get(&"a"), Some(&10));
        assert_eq!(list.get(&"b"), Some(&2));
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn remove_returns_value_and_missing_keys_are_none() {
        let mut list = SkipList::new();
        for key in 0..5 {
            list.insert(key, key * 100);
        }
        assert_eq!(list.remove(&2), Some(200));
        assert_eq!(list.remove(&2), None);
        assert_eq!(list.remove(&99), None);
        assert_eq!(list.get(&2), None);
        assert_eq!(list.len(), 4);
    }

    #[test]
    fn iter_yields_entries_in_key_order() {
        let mut list = SkipList::new();
        for key in [5, 1, 4, 2, 3] {
            list.insert(key, key * 10);
        }
        let pairs: Vec<(i32, i32)> = list.iter().map(|(k, v)| (*k, *v)).collect();
        assert_eq!(pairs, [(1, 10), (2, 20), (3, 30), (4, 40), (5, 50)]);
    }

    #[test]
    fn reuses_slots_after_removing_everything() {
        let mut list = SkipList::default();
        for key in 0..50 {
            list.insert(key, ());
        }
        for key in 0..50 {
            assert!(list.remove(&key).is_some());
        }
        assert!(list.is_empty());
        for key in [9, 3, 7] {
            list.insert(key, ());
        }
        let keys: Vec<i32> = list.iter().map(|(k, _)| *k).collect();
        assert_eq!(keys, [3, 7, 9]);
        assert_eq!(list.nodes.len(), 51);
    }

    #[test]
    fn matches_btreemap_under_random_operations() {
        let mut list = SkipList::with_seed(7);
        let mut model = BTreeMap::new();
        let mut rng = XorShift64::new(12_345);
        for step in 0..2000u64 {
            let key = rng.next_u64() % 64;
            if rng.next_u64() % 3 == 0 {
                assert_eq!(list.remove(&key), model.remove(&key));
            } else {
                assert_eq!(list.insert(key, step), model.insert(key, step));
            }
            assert_eq!(list.len(), model.len());
        }
        let pairs: Vec<(u64, u64)> = list.iter().map(|(k, v)| (*k, *v)).collect();
        let expected: Vec<(u64, u64)> = model.into_iter().collect();
        assert_eq!(pairs, expected);
    }

    #[test]
    fn get_mut_edits_the_value_in_place() {
        let mut list: SkipList<&str, Vec<i32>> = SkipList::new();
        list.insert("xs", vec![1]);
        if let Some(values) = list.get_mut(&"xs") {
            values.push(2);
        }
        assert_eq!(list.get(&"xs"), Some(&vec![1, 2]));
        assert!(list.get_mut(&"missing").is_none());
    }

    #[test]
    fn contains_key_reports_membership() {
        let list: SkipList<i32, char> = [(4, 'd'), (8, 'h')].into_iter().collect();
        assert!(list.contains_key(&4));
        assert!(!list.contains_key(&5));
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn collect_keeps_the_last_value_for_duplicate_keys() {
        let list: SkipList<&str, i32> = [("k", 1), ("j", 2), ("k", 3)].into_iter().collect();
        assert_eq!(list.len(), 2);
        assert_eq!(list.get(&"k"), Some(&3));
    }
}
