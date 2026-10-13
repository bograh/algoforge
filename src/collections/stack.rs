//! Stack.

/// A last-in, first-out stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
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

    /// Returns the number of values on the stack.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the stack holds no values.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}
