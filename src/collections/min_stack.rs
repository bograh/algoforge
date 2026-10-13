//! Min stack.

/// A last-in, first-out stack that also reports its smallest value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinStack<T> {
    items: Vec<T>,
    /// Running minimums, bottom to top. The last entry is the minimum of `items`.
    mins: Vec<T>,
}

impl<T: Ord + Clone> MinStack<T> {
    /// Creates an empty stack.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            mins: Vec::new(),
        }
    }

    /// Pushes `value` onto the top of the stack.
    pub fn push(&mut self, value: T) {
        let is_min = match self.mins.last() {
            Some(current) => value <= *current,
            None => true,
        };
        if is_min {
            self.mins.push(value.clone());
        }
        self.items.push(value);
    }

    /// Removes and returns the top value, or `None` if the stack is empty.
    pub fn pop(&mut self) -> Option<T> {
        let value = self.items.pop()?;
        // A value equal to the current minimum has a matching entry in `mins`.
        if self.mins.last() == Some(&value) {
            self.mins.pop();
        }
        Some(value)
    }

    /// Returns a reference to the top value without removing it.
    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    /// Returns a reference to the smallest value on the stack, in O(1).
    pub fn min(&self) -> Option<&T> {
        self.mins.last()
    }

    /// Returns the number of values on the stack.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if the stack holds no values.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T: Ord + Clone> Default for MinStack<T> {
    fn default() -> Self {
        Self::new()
    }
}
