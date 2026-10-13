//! Queue built from two stacks.

/// A first-in, first-out queue implemented with two stacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwoStackQueue<T> {
    inbox: Vec<T>,
    outbox: Vec<T>,
}

impl<T> TwoStackQueue<T> {
    /// Creates an empty queue.
    pub fn new() -> Self {
        todo!()
    }

    /// Adds `value` to the back of the queue.
    pub fn enqueue(&mut self, _value: T) {
        todo!()
    }

    /// Removes and returns the front value, or `None` if the queue is empty.
    pub fn dequeue(&mut self) -> Option<T> {
        todo!()
    }

    /// Returns a reference to the front value without removing it.
    pub fn peek(&mut self) -> Option<&T> {
        todo!()
    }

    /// Returns the number of values in the queue.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the queue holds no values.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

impl<T> Default for TwoStackQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}
