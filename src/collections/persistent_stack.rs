//! Persistent stack.

use std::rc::Rc;

/// A cell of the linked list. Cells are shared between stacks through `Rc`.
struct Node<T> {
    value: T,
    next: Option<Rc<Node<T>>>,
    len: usize,
}

/// An immutable last-in, first-out stack that shares structure between versions.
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
