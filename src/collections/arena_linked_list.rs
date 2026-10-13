//! Arena linked list.
//!
//! Nodes are stored in one `Vec` and point at their neighbours by index instead
//! of by pointer. This keeps the list entirely safe code, and it keeps all nodes
//! in one allocation that is reused: a popped node goes onto a free list and the
//! next push takes its slot back. Each node has a `prev` and a `next` index, so
//! the list is doubly linked, with separate head and tail indices.
//!
//! - `push_*`, `pop_*`, `front`, `back`, `len`: O(1) amortised
//! - `iter`: O(1) per step
//! - Space: O(peak length); freed slots are reused rather than returned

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
        Self {
            nodes: Vec::new(),
            head: None,
            tail: None,
            free: None,
            len: 0,
        }
    }

    /// Creates an empty list with room for `capacity` nodes before the arena grows.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            nodes: Vec::with_capacity(capacity),
            head: None,
            tail: None,
            free: None,
            len: 0,
        }
    }

    /// Removes every element. Storage is kept for reuse by later pushes.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.head = None;
        self.tail = None;
        self.free = None;
        self.len = 0;
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the list has no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Stores `elem` in a free slot if one exists, otherwise in a new one.
    fn alloc(&mut self, elem: T) -> usize {
        match self.free {
            Some(index) => {
                self.free = self.nodes[index].next.take();
                self.nodes[index].elem = Some(elem);
                index
            }
            None => {
                self.nodes.push(Node {
                    elem: Some(elem),
                    prev: None,
                    next: None,
                });
                self.nodes.len() - 1
            }
        }
    }

    /// Puts an emptied slot on the free list so a later push can reuse it.
    fn release(&mut self, index: usize) {
        self.nodes[index].next = self.free;
        self.free = Some(index);
    }

    /// Adds `elem` to the front of the list.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::arena_linked_list::ArenaList;
    ///
    /// let mut list = ArenaList::new();
    /// list.push_back(2);
    /// list.push_front(1);
    /// assert_eq!(list.front(), Some(&1));
    /// ```
    pub fn push_front(&mut self, elem: T) {
        let index = self.alloc(elem);
        self.nodes[index].next = self.head;
        match self.head {
            Some(head) => self.nodes[head].prev = Some(index),
            None => self.tail = Some(index),
        }
        self.head = Some(index);
        self.len += 1;
    }

    /// Adds `elem` to the back of the list.
    pub fn push_back(&mut self, elem: T) {
        let index = self.alloc(elem);
        self.nodes[index].prev = self.tail;
        match self.tail {
            Some(tail) => self.nodes[tail].next = Some(index),
            None => self.head = Some(index),
        }
        self.tail = Some(index);
        self.len += 1;
    }

    /// Removes and returns the front element.
    pub fn pop_front(&mut self) -> Option<T> {
        let index = self.head?;
        let next = self.nodes[index].next.take();
        let elem = self.nodes[index].elem.take();
        self.head = next;
        match next {
            Some(next) => self.nodes[next].prev = None,
            None => self.tail = None,
        }
        self.release(index);
        self.len -= 1;
        elem
    }

    /// Removes and returns the back element.
    pub fn pop_back(&mut self) -> Option<T> {
        let index = self.tail?;
        let prev = self.nodes[index].prev.take();
        let elem = self.nodes[index].elem.take();
        self.tail = prev;
        match prev {
            Some(prev) => self.nodes[prev].next = None,
            None => self.head = None,
        }
        self.release(index);
        self.len -= 1;
        elem
    }

    /// Returns a reference to the front element.
    pub fn front(&self) -> Option<&T> {
        let index = self.head?;
        self.nodes[index].elem.as_ref()
    }

    /// Returns a reference to the back element.
    pub fn back(&self) -> Option<&T> {
        let index = self.tail?;
        self.nodes[index].elem.as_ref()
    }

    /// Iterates over the elements from front to back.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::arena_linked_list::ArenaList;
    ///
    /// let mut list = ArenaList::new();
    /// list.push_back(1);
    /// list.push_back(2);
    /// let values: Vec<i32> = list.iter().copied().collect();
    /// assert_eq!(values, [1, 2]);
    /// ```
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            nodes: &self.nodes,
            next: self.head,
        }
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
        let index = self.next?;
        let nodes = self.nodes;
        self.next = nodes[index].next;
        nodes[index].elem.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_list_is_empty() {
        let mut list: ArenaList<u8> = ArenaList::default();
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert_eq!(list.front(), None);
        assert_eq!(list.back(), None);
        assert_eq!(list.pop_front(), None);
        assert_eq!(list.pop_back(), None);
    }

    #[test]
    fn push_back_and_pop_front_is_fifo() {
        let mut list = ArenaList::new();
        list.push_back('a');
        list.push_back('b');
        list.push_back('c');
        assert_eq!(list.front(), Some(&'a'));
        assert_eq!(list.back(), Some(&'c'));
        assert_eq!(list.pop_front(), Some('a'));
        assert_eq!(list.pop_front(), Some('b'));
        assert_eq!(list.pop_front(), Some('c'));
        assert!(list.is_empty());
    }

    #[test]
    fn push_front_and_pop_back_is_fifo_from_the_other_end() {
        let mut list = ArenaList::new();
        list.push_front(1);
        list.push_front(2);
        list.push_front(3);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), [3, 2, 1]);
        assert_eq!(list.pop_back(), Some(1));
        assert_eq!(list.pop_back(), Some(2));
        assert_eq!(list.pop_back(), Some(3));
        assert_eq!(list.pop_back(), None);
    }

    #[test]
    fn iter_follows_list_order_across_both_ends() {
        let mut list = ArenaList::new();
        list.push_back(2);
        list.push_back(3);
        list.push_front(1);
        list.push_back(4);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), [1, 2, 3, 4]);
        assert_eq!(list.len(), 4);
    }

    #[test]
    fn popped_slots_are_reused() {
        let mut list = ArenaList::new();
        list.push_back(1);
        list.push_back(2);
        list.push_back(3);
        assert_eq!(list.pop_front(), Some(1));
        list.push_back(4);
        assert_eq!(list.nodes.len(), 3);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), [2, 3, 4]);
    }

    #[test]
    fn emptying_and_refilling_resets_both_ends() {
        let mut list = ArenaList::new();
        list.push_back(10);
        assert_eq!(list.pop_back(), Some(10));
        assert!(list.is_empty());
        assert_eq!(list.front(), None);
        list.push_front(20);
        assert_eq!(list.back(), Some(&20));
        assert_eq!(list.pop_front(), Some(20));
        assert!(list.is_empty());
    }

    #[test]
    fn with_capacity_starts_empty() {
        let mut list = ArenaList::with_capacity(8);
        assert!(list.is_empty());
        list.push_back('x');
        assert_eq!(list.front(), Some(&'x'));
    }

    #[test]
    fn clear_then_refill_reuses_storage() {
        let mut list = ArenaList::new();
        for value in 0..5 {
            list.push_back(value);
        }
        list.clear();
        assert!(list.is_empty());
        assert_eq!(list.pop_front(), None);
        list.push_front(9);
        list.push_back(10);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), [9, 10]);
        assert_eq!(list.len(), 2);
    }
}
