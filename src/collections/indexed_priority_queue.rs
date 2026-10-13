//! Indexed priority queue.
//!
//! Keys are the integers `0..capacity`, so the queue can keep a `positions` table
//! that maps every key to its slot in the heap. The heap stores keys, and the
//! priorities live in a separate table indexed by key. Because each key knows
//! where it sits, `contains` is a table lookup, and `update` or `remove` can
//! start the sift at the key's slot instead of searching for it.
//!
//! - `insert`, `pop_min`, `update`, `remove`: O(log n)
//! - `peek_min`, `contains`, `len`: O(1)
//! - Space: O(capacity) for the position and priority tables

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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::indexed_priority_queue::IndexedPriorityQueue;
    ///
    /// let mut queue = IndexedPriorityQueue::new(3);
    /// queue.insert(0, 9);
    /// queue.insert(2, 4);
    /// assert_eq!(queue.pop_min(), Some((2, 4)));
    /// ```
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

    /// Changes the priority of a key that is already present, moving it to its new
    /// place in the heap. Returns `false` if the key is not present.
    pub fn update(&mut self, key: usize, priority: P) -> bool {
        let Some(index) = self.positions.get(key).copied().flatten() else {
            return false;
        };
        self.priorities[key] = Some(priority);
        // Only one of these moves the key; the other finds it already in order.
        let index = self.sift_up(index);
        self.sift_down(index);
        true
    }

    /// Removes `key` and returns its priority, or `None` if the key is not present.
    pub fn remove(&mut self, key: usize) -> Option<P> {
        let index = self.positions.get(key).copied().flatten()?;
        let last = self.heap.len() - 1;
        self.swap_slots(index, last);
        self.heap.pop();
        self.positions[key] = None;
        let priority = self.priorities[key].take();
        // The key that moved into `index` may need to go either way.
        if index < self.heap.len() {
            let index = self.sift_up(index);
            self.sift_down(index);
        }
        priority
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_queue() {
        let mut queue: IndexedPriorityQueue<u32> = IndexedPriorityQueue::new(4);
        assert!(queue.is_empty());
        assert_eq!(queue.capacity(), 4);
        assert_eq!(queue.peek_min(), None);
        assert_eq!(queue.pop_min(), None);
    }

    #[test]
    fn rejects_duplicates_and_out_of_range_keys() {
        let mut queue = IndexedPriorityQueue::new(3);
        assert!(queue.insert(1, 10));
        assert!(!queue.insert(1, 5));
        assert!(!queue.insert(3, 5));
        assert_eq!(queue.len(), 1);
        assert!(queue.contains(1));
        assert!(!queue.contains(3));
    }

    #[test]
    fn pops_in_ascending_priority_order() {
        let mut queue = IndexedPriorityQueue::new(5);
        queue.insert(0, 40);
        queue.insert(1, 10);
        queue.insert(2, 30);
        queue.insert(3, 20);
        let mut order = Vec::new();
        while let Some(entry) = queue.pop_min() {
            order.push(entry);
        }
        assert_eq!(order, [(1, 10), (3, 20), (2, 30), (0, 40)]);
        assert!(!queue.contains(1));
    }

    #[test]
    fn peek_shows_minimum_without_removing() {
        let mut queue = IndexedPriorityQueue::new(3);
        queue.insert(2, 'z');
        queue.insert(0, 'm');
        assert_eq!(queue.peek_min(), Some((0, &'m')));
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.pop_min(), Some((0, 'm')));
    }

    #[test]
    fn key_can_be_reinserted_after_pop() {
        let mut queue = IndexedPriorityQueue::new(2);
        queue.insert(0, 1);
        assert_eq!(queue.pop_min(), Some((0, 1)));
        assert!(queue.insert(0, 7));
        assert_eq!(queue.peek_min(), Some((0, &7)));
    }

    #[test]
    fn randomised_check_against_sorted_model() {
        let keys = 64;
        let mut state: u64 = 2024;
        let mut queue = IndexedPriorityQueue::new(keys);
        let mut model: Vec<(u32, usize)> = Vec::new();
        for key in 0..keys {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            // Low bits hold the key, so every priority is distinct and the order is fixed.
            let priority = (state >> 40) as u32 * 64 + key as u32;
            assert!(queue.insert(key, priority));
            model.push((priority, key));
        }
        model.sort();
        for (priority, key) in model {
            assert_eq!(queue.pop_min(), Some((key, priority)));
        }
        assert!(queue.is_empty());
    }

    #[test]
    fn update_moves_a_key_in_either_direction() {
        let mut queue = IndexedPriorityQueue::new(3);
        queue.insert(0, 10);
        queue.insert(1, 20);
        queue.insert(2, 30);
        assert!(queue.update(2, 5));
        assert_eq!(queue.peek_min(), Some((2, &5)));
        assert!(queue.update(2, 50));
        assert_eq!(queue.pop_min(), Some((0, 10)));
        assert_eq!(queue.pop_min(), Some((1, 20)));
        assert_eq!(queue.pop_min(), Some((2, 50)));
    }

    #[test]
    fn update_of_absent_key_is_rejected() {
        let mut queue = IndexedPriorityQueue::new(2);
        assert!(!queue.update(0, 1));
        assert!(!queue.update(9, 1));
    }

    #[test]
    fn remove_takes_out_an_arbitrary_key() {
        let mut queue = IndexedPriorityQueue::new(4);
        for (key, priority) in [(0, 4), (1, 1), (2, 3), (3, 2)] {
            queue.insert(key, priority);
        }
        assert_eq!(queue.remove(2), Some(3));
        assert_eq!(queue.remove(2), None);
        assert!(!queue.contains(2));
        let rest: Vec<(usize, i32)> = std::iter::from_fn(|| queue.pop_min()).collect();
        assert_eq!(rest, [(1, 1), (3, 2), (0, 4)]);
    }
}
