//! Double-ended queue.

/// A growable double-ended queue backed by a ring buffer.
#[derive(Debug, Clone)]
pub struct Deque<T> {
    buf: Vec<Option<T>>,
    head: usize,
    len: usize,
}

impl<T> Deque<T> {
    /// Creates an empty deque. No storage is allocated until the first push.
    pub fn new() -> Self {
        todo!()
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the deque holds no elements.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Adds `value` to the front.
    pub fn push_front(&mut self, _value: T) {
        todo!()
    }

    /// Adds `value` to the back.
    pub fn push_back(&mut self, _value: T) {
        todo!()
    }

    /// Removes and returns the front element.
    pub fn pop_front(&mut self) -> Option<T> {
        todo!()
    }

    /// Removes and returns the back element.
    pub fn pop_back(&mut self) -> Option<T> {
        todo!()
    }

    /// Returns a reference to the element at `index`, counting from the front.
    pub fn get(&self, _index: usize) -> Option<&T> {
        todo!()
    }

    /// Returns a reference to the front element.
    pub fn front(&self) -> Option<&T> {
        todo!()
    }

    /// Returns a reference to the back element.
    pub fn back(&self) -> Option<&T> {
        todo!()
    }

    /// Iterates over the elements from front to back.
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        // `todo!()` cannot stand in for an `impl Iterator` return type.
        std::iter::empty()
    }
}

impl<T> Default for Deque<T> {
    fn default() -> Self {
        Self::new()
    }
}
