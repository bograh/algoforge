//! Min stack.

/// A last-in, first-out stack that also reports its smallest value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinStack<T> {
    items: Vec<T>,
    mins: Vec<T>,
}

impl<T: Ord + Clone> MinStack<T> {
    /// Creates an empty stack.
    pub fn new() -> Self {
        todo!()
    }

    /// Pushes `value` onto the top of the stack.
    pub fn push(&mut self, _value: T) {
        todo!()
    }

    /// Removes and returns the top value, or `None` if the stack is empty.
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    /// Returns a reference to the top value without removing it.
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }

    /// Returns a reference to the smallest value on the stack, in O(1).
    pub fn min(&self) -> Option<&T> {
        todo!()
    }

    /// Returns the number of values on the stack.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the stack holds no values.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

impl<T: Ord + Clone> Default for MinStack<T> {
    fn default() -> Self {
        Self::new()
    }
}
