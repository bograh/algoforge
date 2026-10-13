//! Circular buffer.

/// A fixed-capacity queue stored in a ring. When full, pushing overwrites the
/// oldest element.
#[derive(Debug, Clone)]
pub struct CircularBuffer<T> {
    slots: Vec<Option<T>>,
    head: usize,
    len: usize,
}

impl<T> CircularBuffer<T> {
    /// Creates an empty buffer that holds at most `capacity` elements.
    pub fn new(_capacity: usize) -> Self {
        todo!()
    }

    /// Returns the maximum number of elements the buffer can hold.
    pub fn capacity(&self) -> usize {
        todo!()
    }

    /// Returns the number of elements currently stored.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the buffer holds no elements.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Returns `true` if the buffer holds `capacity` elements.
    pub fn is_full(&self) -> bool {
        todo!()
    }

    /// Appends `value` at the back. If the buffer is full, the oldest element is
    /// removed and returned.
    pub fn push(&mut self, _value: T) -> Option<T> {
        todo!()
    }

    /// Removes and returns the oldest element.
    pub fn pop_front(&mut self) -> Option<T> {
        todo!()
    }

    /// Returns a reference to the oldest element.
    pub fn front(&self) -> Option<&T> {
        todo!()
    }

    /// Iterates over the elements from oldest to newest.
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        // `todo!()` cannot stand in for an `impl Iterator` return type.
        std::iter::empty()
    }
}
