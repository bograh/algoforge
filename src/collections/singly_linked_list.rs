//! Singly linked list.

/// A singly linked list that owns its nodes through `Option<Box<Node<T>>>`.
#[derive(Debug)]
pub struct List<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}

#[derive(Debug)]
struct Node<T> {
    elem: T,
    next: Option<Box<Node<T>>>,
}

/// An iterator over shared references to the elements of a [`List`].
#[derive(Debug)]
pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<T> List<T> {
    /// Creates an empty list.
    pub fn new() -> Self {
        todo!()
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the list has no elements.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Adds `elem` to the front of the list.
    pub fn push_front(&mut self, _elem: T) {
        todo!()
    }

    /// Adds `elem` to the back of the list.
    pub fn push_back(&mut self, _elem: T) {
        todo!()
    }

    /// Removes and returns the front element.
    pub fn pop_front(&mut self) -> Option<T> {
        todo!()
    }

    /// Returns a reference to the front element.
    pub fn front(&self) -> Option<&T> {
        todo!()
    }

    /// Iterates over the elements from front to back.
    pub fn iter(&self) -> Iter<'_, T> {
        todo!()
    }
}

impl<T> Default for List<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
