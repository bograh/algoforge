//! Indexed priority queue.

/// A min-priority queue whose keys are the integers `0..capacity`.
///
/// Each key can be present at most once, and its position in the heap is tracked,
/// so membership checks are O(1).
#[derive(Debug, Clone)]
pub struct IndexedPriorityQueue<P> {
    heap: Vec<usize>,
    positions: Vec<Option<usize>>,
    priorities: Vec<Option<P>>,
}

impl<P: Ord> IndexedPriorityQueue<P> {
    /// Creates an empty queue that accepts keys `0..capacity`.
    pub fn new(capacity: usize) -> Self {
        Self {
            heap: Vec::new(),
            positions: vec![None; capacity],
            priorities: std::iter::repeat_with(|| None).take(capacity).collect(),
        }
    }

    /// Returns the number of keys the queue accepts.
    pub fn capacity(&self) -> usize {
        self.positions.len()
    }

    /// Returns the number of keys currently in the queue.
    pub fn len(&self) -> usize {
        self.heap.len()
    }

    /// Returns `true` if the queue holds no keys.
    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    /// Returns `true` if `key` is currently in the queue.
    pub fn contains(&self, key: usize) -> bool {
        self.positions.get(key).is_some_and(Option::is_some)
    }

    /// Inserts `key` with `priority`. Returns `false`, changing nothing, if the key
    /// is out of range or already present.
    pub fn insert(&mut self, key: usize, priority: P) -> bool {
        if self.contains(key) || key >= self.capacity() {
            return false;
        }
        self.priorities[key] = Some(priority);
        self.heap.push(key);
        let index = self.heap.len() - 1;
        self.positions[key] = Some(index);
        self.sift_up(index);
        true
    }

    /// Returns the key with the smallest priority, and that priority, without
    /// removing it.
    pub fn peek_min(&self) -> Option<(usize, &P)> {
        let &key = self.heap.first()?;
        self.priorities[key]
            .as_ref()
            .map(|priority| (key, priority))
    }

    /// Removes and returns the key with the smallest priority, and that priority.
    pub fn pop_min(&mut self) -> Option<(usize, P)> {
        let last = self.heap.len().checked_sub(1)?;
        self.swap_slots(0, last);
        let key = self.heap.pop()?;
        self.positions[key] = None;
        let priority = self.priorities[key].take()?;
        if !self.heap.is_empty() {
            self.sift_down(0);
        }
        Some((key, priority))
    }

    /// Compares the keys stored at two heap slots by their priorities.
    fn less(&self, a: usize, b: usize) -> bool {
        self.priorities[self.heap[a]] < self.priorities[self.heap[b]]
    }

    /// Swaps two heap slots and keeps the position table in step.
    fn swap_slots(&mut self, a: usize, b: usize) {
        self.heap.swap(a, b);
        self.positions[self.heap[a]] = Some(a);
        self.positions[self.heap[b]] = Some(b);
    }

    /// Moves the slot at `index` up while it is smaller than its parent, returning
    /// its final slot.
    fn sift_up(&mut self, mut index: usize) -> usize {
        while index > 0 {
            let parent = (index - 1) / 2;
            if !self.less(index, parent) {
                break;
            }
            self.swap_slots(index, parent);
            index = parent;
        }
        index
    }

    /// Moves the slot at `index` down while a child is smaller than it.
    fn sift_down(&mut self, mut index: usize) {
        let len = self.heap.len();
        loop {
            let left = 2 * index + 1;
            let right = left + 1;
            let mut smallest = index;
            if left < len && self.less(left, smallest) {
                smallest = left;
            }
            if right < len && self.less(right, smallest) {
                smallest = right;
            }
            if smallest == index {
                break;
            }
            self.swap_slots(index, smallest);
            index = smallest;
        }
    }
}
