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
        todo!()
    }

    /// Returns a new stack with `value` on top.
    ///
    /// `self` is not changed, and the new stack shares its nodes with it.
    pub fn push(&self, _value: T) -> Self {
        todo!()
    }

    /// Returns the top value and the stack below it, or `None` if the stack is empty.
    pub fn pop(&self) -> Option<(&T, Self)> {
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

    /// Iterates over the values from top to bottom.
    pub fn iter(&self) -> Iter<'_, T> {
        todo!()
    }
}

impl<T> Default for PersistentStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for PersistentStack<T> {
    fn clone(&self) -> Self {
        todo!()
    }
}
