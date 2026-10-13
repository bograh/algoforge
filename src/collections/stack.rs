//! A last-in, first-out stack.
//!
//! Values are kept in a `Vec` with the top at the end, so every operation is a
//! constant-time operation on the end of the vector. The stack grows and shrinks
//! with the `Vec`, and iteration walks from the top down.
//!
//! - Push, pop, peek and len: O(1) amortised for push, O(1) otherwise
//! - Space: O(n)

/// A last-in, first-out stack.
///
/// # Examples
///
/// ```
/// use algoforge::collections::stack::Stack;
///
/// let mut stack = Stack::new();
/// stack.push('a');
/// stack.push('b');
/// assert_eq!(stack.pop(), Some('b'));
/// assert_eq!(stack.peek(), Some(&'a'));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    /// Creates an empty stack.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Pushes `value` onto the top of the stack.
    pub fn push(&mut self, value: T) {
        self.items.push(value);
    }

    /// Removes and returns the top value, or `None` if the stack is empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::stack::Stack;
    ///
    /// let mut stack: Stack<i32> = Stack::new();
    /// assert_eq!(stack.pop(), None);
    /// stack.push(7);
    /// assert_eq!(stack.pop(), Some(7));
    /// ```
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Returns a reference to the top value without removing it.
    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    /// Returns a mutable reference to the top value without removing it.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.items.last_mut()
    }

    /// Iterates over the values from top to bottom, without removing them.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter().rev()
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

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> FromIterator<T> for Stack<T> {
    /// Builds a stack in which the last item yielded is on top.
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self {
            items: iter.into_iter().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stack_is_empty() {
        let stack: Stack<i32> = Stack::new();
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
        assert_eq!(stack.peek(), None);
    }

    #[test]
    fn pop_returns_values_in_reverse_push_order() {
        let mut stack = Stack::new();
        for value in [1, 2, 3] {
            stack.push(value);
        }
        assert_eq!(stack.pop(), Some(3));
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.pop(), Some(1));
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn peek_does_not_remove() {
        let mut stack = Stack::new();
        stack.push("a");
        stack.push("b");
        assert_eq!(stack.peek(), Some(&"b"));
        assert_eq!(stack.len(), 2);
    }

    #[test]
    fn len_tracks_pushes_and_pops() {
        let mut stack = Stack::default();
        for i in 0..10 {
            stack.push(i);
        }
        for _ in 0..4 {
            stack.pop();
        }
        assert_eq!(stack.len(), 6);
        assert!(!stack.is_empty());
    }

    #[test]
    fn works_with_owned_values() {
        let mut stack = Stack::new();
        stack.push(String::from("first"));
        stack.push(String::from("second"));
        assert_eq!(stack.pop().as_deref(), Some("second"));
    }

    #[test]
    fn peek_mut_edits_the_top_in_place() {
        let mut stack: Stack<i32> = [1, 2].into_iter().collect();
        if let Some(top) = stack.peek_mut() {
            *top *= 10;
        }
        assert_eq!(stack.pop(), Some(20));
    }

    #[test]
    fn iter_goes_from_top_to_bottom() {
        let stack: Stack<char> = "abc".chars().collect();
        let order: String = stack.iter().collect();
        assert_eq!(order, "cba");
        assert_eq!(stack.len(), 3);
    }
}
