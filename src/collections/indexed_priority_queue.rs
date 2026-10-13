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
    pub fn new(_capacity: usize) -> Self {
        todo!()
    }

    /// Returns the number of keys the queue accepts.
    pub fn capacity(&self) -> usize {
        todo!()
    }

    /// Returns the number of keys currently in the queue.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the queue holds no keys.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Returns `true` if `key` is currently in the queue.
    pub fn contains(&self, _key: usize) -> bool {
        todo!()
    }

    /// Inserts `key` with `priority`. Returns `false`, changing nothing, if the key
    /// is out of range or already present.
    pub fn insert(&mut self, _key: usize, _priority: P) -> bool {
        todo!()
    }

    /// Returns the key with the smallest priority, and that priority, without
    /// removing it.
    pub fn peek_min(&self) -> Option<(usize, &P)> {
        todo!()
    }

    /// Removes and returns the key with the smallest priority, and that priority.
    pub fn pop_min(&mut self) -> Option<(usize, P)> {
        todo!()
    }
}
