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
        Self {
            nodes: Vec::new(),
            head: None,
            tail: None,
            free: None,
            len: 0,
        }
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
