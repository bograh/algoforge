//! Persistent stack.
//!
//! A stack that is never changed in place. `push` returns a new stack whose
//! first node points at the old head, so the two versions share every node
//! below the new top. Nodes are reference counted with `Rc`, and a node is
//! freed once no stack refers to it.
//!
//! Dropping is iterative. A long chain is unlinked one node at a time, so
//! dropping a stack of hundreds of thousands of values cannot overflow the
//! call stack.
//!
//! - Push, pop, peek, len, is_empty and clone: O(1)
//! - Iterating over every value: O(n)
//! - Dropping the last reference to a chain of n nodes: O(n)
//! - Space: O(1) extra per push, and versions share their common tail
//! - Not `Send` or `Sync`, because `Rc` is not thread-safe

use std::fmt;
use std::rc::Rc;

/// A cell of the linked list. Cells are shared between stacks through `Rc`.
struct Node<T> {
    value: T,
    next: Option<Rc<Node<T>>>,
    len: usize,
}

/// An immutable last-in, first-out stack that shares structure between versions.
///
/// # Examples
///
/// ```
/// use algoforge::collections::persistent_stack::PersistentStack;
///
/// let base = PersistentStack::new().push(1).push(2);
/// let extended = base.push(3);
/// assert_eq!(base.peek(), Some(&2));
/// assert_eq!(extended.peek(), Some(&3));
/// assert_eq!(extended.len(), 3);
/// ```
pub struct PersistentStack<T> {
    head: Option<Rc<Node<T>>>,
}

/// Iterator over the values of a [`PersistentStack`], from top to bottom.
pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<T> PersistentStack<T> {
    /// Creates an empty stack.
    pub fn new() -> Self {
        Self { head: None }
    }

    /// Returns a new stack with `value` on top.
    ///
    /// `self` is not changed, and the new stack shares its nodes with it.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::persistent_stack::PersistentStack;
    ///
    /// let stack = PersistentStack::new().push("a");
    /// let newer = stack.push("b");
    /// assert_eq!(stack.len(), 1);
    /// assert_eq!(newer.peek(), Some(&"b"));
    /// ```
    pub fn push(&self, value: T) -> Self {
        let node = Node {
            value,
            next: self.head.clone(),
            len: self.len() + 1,
        };
        Self {
            head: Some(Rc::new(node)),
        }
    }

    /// Returns the top value and the stack below it, or `None` if the stack is empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::persistent_stack::PersistentStack;
    ///
    /// let stack = PersistentStack::new().push('a').push('b');
    /// let (top, rest) = stack.pop().unwrap();
    /// assert_eq!(*top, 'b');
    /// assert_eq!(rest.peek(), Some(&'a'));
    /// ```
    pub fn pop(&self) -> Option<(&T, Self)> {
        let node = self.head.as_ref()?;
        let rest = Self {
            head: node.next.clone(),
        };
        Some((&node.value, rest))
    }

    /// Returns a reference to the top value without removing it.
    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.value)
    }

    /// Returns the number of values on the stack.
    pub fn len(&self) -> usize {
        self.head.as_ref().map_or(0, |node| node.len)
    }

    /// Returns `true` if the stack holds no values.
    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    /// Iterates over the values from top to bottom.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        self.next = node.next.as_deref();
        Some(&node.value)
    }
}

impl<T> Default for PersistentStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for PersistentStack<T> {
    fn clone(&self) -> Self {
        Self {
            head: self.head.clone(),
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for PersistentStack<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T> FromIterator<T> for PersistentStack<T> {
    /// Builds a stack in which the last item yielded is on top.
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        iter.into_iter()
            .fold(Self::new(), |stack, value| stack.push(value))
    }
}

impl<T> Drop for PersistentStack<T> {
    fn drop(&mut self) {
        // The default drop recurses once per node and overflows the call stack
        // on long chains. Unlink nodes one at a time instead, and stop at the
        // first node that another stack still shares.
        let mut current = self.head.take();
        while let Some(rc) = current {
            match Rc::try_unwrap(rc) {
                Ok(mut node) => current = node.next.take(),
                Err(_) => break,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stack_is_empty() {
        let stack: PersistentStack<i32> = PersistentStack::new();
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
        assert_eq!(stack.peek(), None);
        assert!(stack.pop().is_none());
    }

    #[test]
    fn pop_returns_values_in_reverse_push_order() {
        let stack = PersistentStack::new().push(1).push(2).push(3);
        let (top, rest) = stack.pop().unwrap();
        assert_eq!(*top, 3);
        let (second, rest) = rest.pop().unwrap();
        assert_eq!(*second, 2);
        assert_eq!(rest.len(), 1);
        assert_eq!(rest.peek(), Some(&1));
    }

    #[test]
    fn push_leaves_earlier_versions_unchanged() {
        let base = PersistentStack::new().push("a");
        let left = base.push("b");
        let right = base.push("c");
        assert_eq!(base.len(), 1);
        assert_eq!(base.peek(), Some(&"a"));
        assert_eq!(left.peek(), Some(&"b"));
        assert_eq!(right.peek(), Some(&"c"));
        let (_, below) = left.pop().unwrap();
        assert_eq!(below.peek(), Some(&"a"));
    }

    #[test]
    fn clone_shares_the_same_nodes() {
        let stack = PersistentStack::new().push(10).push(20);
        let copy = stack.clone();
        assert_eq!(copy.len(), 2);
        assert_eq!(copy.peek(), Some(&20));
        let original_top = stack.head.as_ref().unwrap();
        let copied_top = copy.head.as_ref().unwrap();
        assert!(Rc::ptr_eq(original_top, copied_top));
    }

    #[test]
    fn iter_goes_from_top_to_bottom() {
        let stack = PersistentStack::new().push('a').push('b').push('c');
        let order: String = stack.iter().copied().collect();
        assert_eq!(order, "cba");
        assert_eq!(stack.len(), 3);
    }

    #[test]
    fn pop_of_single_value_leaves_empty_stack() {
        let one = PersistentStack::new().push(1);
        let (value, rest) = one.pop().unwrap();
        assert_eq!(*value, 1);
        assert!(rest.is_empty());
        assert!(rest.pop().is_none());
    }

    #[test]
    fn dropping_a_long_chain_does_not_overflow_the_stack() {
        let mut stack = PersistentStack::new();
        for i in 0..100_000 {
            stack = stack.push(i);
        }
        assert_eq!(stack.len(), 100_000);
        drop(stack);
    }

    #[test]
    fn collect_puts_the_last_item_on_top() {
        let stack: PersistentStack<i32> = (1..=3).collect();
        assert_eq!(stack.len(), 3);
        assert_eq!(stack.peek(), Some(&3));
        let order: Vec<i32> = stack.iter().copied().collect();
        assert_eq!(order, [3, 2, 1]);
    }

    #[test]
    fn debug_lists_values_from_top_to_bottom() {
        let stack = PersistentStack::new().push(1).push(2);
        assert_eq!(format!("{stack:?}"), "[2, 1]");
        let empty: PersistentStack<i32> = PersistentStack::new();
        assert_eq!(format!("{empty:?}"), "[]");
    }
}
