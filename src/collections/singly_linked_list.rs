//! Singly linked list.
//!
//! Each node owns the next one through `Option<Box<Node<T>>>`, so the list has
//! a single owner at every point and needs no raw pointers. The head is the only
//! entry point: `push_front`, `pop_front` and `front` touch just the head node.
//! `push_back` has no tail pointer, so it walks to the end first.
//!
//! - `push_front`, `pop_front`, `front`, `len`: O(1)
//! - `push_back`, `iter` setup: O(n) for `push_back`; `iter` yields in O(1) per step
//! - `reverse`: O(n) time, O(1) extra space
//! - Dropping unlinks nodes in a loop, so the stack depth stays constant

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
        Self { head: None, len: 0 }
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the list has no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Adds `elem` to the front of the list.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::singly_linked_list::List;
    ///
    /// let mut list = List::new();
    /// list.push_front(2);
    /// list.push_front(1);
    /// assert_eq!(list.pop_front(), Some(1));
    /// ```
    pub fn push_front(&mut self, elem: T) {
        let next = self.head.take();
        self.head = Some(Box::new(Node { elem, next }));
        self.len += 1;
    }

    /// Adds `elem` to the back of the list.
    pub fn push_back(&mut self, elem: T) {
        let mut cursor = &mut self.head;
        while let Some(node) = cursor {
            cursor = &mut node.next;
        }
        *cursor = Some(Box::new(Node { elem, next: None }));
        self.len += 1;
    }

    /// Removes and returns the front element.
    pub fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            self.len -= 1;
            node.elem
        })
    }

    /// Returns a reference to the front element.
    pub fn front(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.elem)
    }

    /// Reverses the order of the elements in place.
    pub fn reverse(&mut self) {
        let mut reversed: Option<Box<Node<T>>> = None;
        let mut cursor = self.head.take();
        while let Some(mut node) = cursor {
            cursor = node.next.take();
            node.next = reversed;
            reversed = Some(node);
        }
        self.head = reversed;
    }

    /// Iterates over the elements from front to back.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::singly_linked_list::List;
    ///
    /// let mut list = List::new();
    /// list.push_back(1);
    /// list.push_back(2);
    /// let values: Vec<i32> = list.iter().copied().collect();
    /// assert_eq!(values, [1, 2]);
    /// ```
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
        }
    }
}

impl<T> Default for List<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        // Unlink nodes one at a time so the default recursive drop cannot overflow
        // the stack on long lists.
        let mut cursor = self.head.take();
        while let Some(mut node) = cursor {
            cursor = node.next.take();
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.elem
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_list_is_empty() {
        let mut list: List<i32> = List::default();
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert_eq!(list.pop_front(), None);
        assert_eq!(list.front(), None);
        assert_eq!(list.iter().next(), None);
    }

    #[test]
    fn push_front_is_lifo() {
        let mut list = List::new();
        list.push_front(1);
        list.push_front(2);
        list.push_front(3);
        assert_eq!(list.front(), Some(&3));
        assert_eq!(list.pop_front(), Some(3));
        assert_eq!(list.pop_front(), Some(2));
        assert_eq!(list.pop_front(), Some(1));
        assert_eq!(list.pop_front(), None);
    }

    #[test]
    fn push_back_is_fifo() {
        let mut list = List::new();
        list.push_back('a');
        list.push_back('b');
        list.push_back('c');
        assert_eq!(list.len(), 3);
        assert_eq!(list.pop_front(), Some('a'));
        assert_eq!(list.pop_front(), Some('b'));
        assert_eq!(list.pop_front(), Some('c'));
    }

    #[test]
    fn iter_follows_list_order() {
        let mut list = List::new();
        list.push_back(2);
        list.push_back(3);
        list.push_front(1);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), [1, 2, 3]);
        assert_eq!(list.len(), 3);
    }

    #[test]
    fn dropping_a_long_list_does_not_overflow() {
        let mut list = List::new();
        for value in 0..100_000 {
            list.push_front(value);
        }
        assert_eq!(list.len(), 100_000);
        drop(list);
    }

    #[test]
    fn reverse_flips_the_order() {
        let mut list = List::new();
        for value in 1..=4 {
            list.push_back(value);
        }
        list.reverse();
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), [4, 3, 2, 1]);
        assert_eq!(list.len(), 4);
        list.reverse();
        assert_eq!(list.front(), Some(&1));
    }

    #[test]
    fn reverse_of_empty_and_single_is_a_no_op() {
        let mut empty: List<u8> = List::new();
        empty.reverse();
        assert!(empty.is_empty());
        let mut one = List::new();
        one.push_back(5);
        one.reverse();
        assert_eq!(one.front(), Some(&5));
    }
}
