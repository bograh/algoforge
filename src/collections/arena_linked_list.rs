//! Arena linked list.

/// A doubly linked list whose nodes live in a `Vec` and refer to each other by index.
#[derive(Debug)]
pub struct ArenaList<T> {
    nodes: Vec<Node<T>>,
    head: Option<usize>,
    tail: Option<usize>,
    free: Option<usize>,
    len: usize,
}

#[derive(Debug)]
struct Node<T> {
    elem: Option<T>,
    prev: Option<usize>,
    next: Option<usize>,
}

/// An iterator over shared references to the elements of an [`ArenaList`].
#[derive(Debug)]
pub struct Iter<'a, T> {
    nodes: &'a [Node<T>],
    next: Option<usize>,
}

impl<T> ArenaList<T> {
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

    /// Removes and returns the back element.
    pub fn pop_back(&mut self) -> Option<T> {
        todo!()
    }

    /// Returns a reference to the front element.
    pub fn front(&self) -> Option<&T> {
        todo!()
    }

    /// Returns a reference to the back element.
    pub fn back(&self) -> Option<&T> {
        todo!()
    }

    /// Iterates over the elements from front to back.
    pub fn iter(&self) -> Iter<'_, T> {
        todo!()
    }
}

impl<T> Default for ArenaList<T> {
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
