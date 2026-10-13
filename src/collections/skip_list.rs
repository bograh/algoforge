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
