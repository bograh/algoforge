//! Binary heap.

/// A max-heap stored in a `Vec`, where each parent is at least as large as its
/// children.
#[derive(Debug, Clone)]
pub struct BinaryHeap<T> {
    data: Vec<T>,
}

impl<T> BinaryHeap<T> {
    /// Creates an empty heap.
    pub fn new() -> Self {
        todo!()
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the heap holds no elements.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Returns a reference to the largest element without removing it.
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }
}

impl<T: Ord> BinaryHeap<T> {
    /// Adds `value` to the heap.
    pub fn push(&mut self, _value: T) {
        todo!()
    }

    /// Removes and returns the largest element.
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    /// Consumes the heap and returns its elements in ascending order.
    pub fn into_sorted_vec(self) -> Vec<T> {
        todo!()
    }
}

impl<T> Default for BinaryHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}
