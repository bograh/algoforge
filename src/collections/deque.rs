//! Double-ended queue.

/// A growable double-ended queue backed by a ring buffer.
#[derive(Debug, Clone)]
pub struct Deque<T> {
    buf: Vec<Option<T>>,
    head: usize,
    len: usize,
}

impl<T> Deque<T> {
    /// Creates an empty deque. No storage is allocated until the first push.
    pub fn new() -> Self {
        Self {
            buf: Vec::new(),
            head: 0,
            len: 0,
        }
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the deque holds no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Maps a logical index (0 is the front) to a slot in `buf`.
    fn slot(&self, index: usize) -> usize {
        (self.head + index) % self.buf.len()
    }

    /// Doubles the storage (or allocates four slots) and moves the elements to the
    /// start of the new buffer.
    fn grow(&mut self) {
        let new_capacity = if self.buf.is_empty() {
            4
        } else {
            self.buf.len() * 2
        };
        let mut new_buf = Vec::with_capacity(new_capacity);
        for index in 0..self.len {
            let slot = self.slot(index);
            new_buf.push(self.buf[slot].take());
        }
        new_buf.resize_with(new_capacity, || None);
        self.buf = new_buf;
        self.head = 0;
    }

    /// Adds `value` to the front.
    pub fn push_front(&mut self, value: T) {
        if self.len == self.buf.len() {
            self.grow();
        }
        self.head = (self.head + self.buf.len() - 1) % self.buf.len();
        self.buf[self.head] = Some(value);
        self.len += 1;
    }

    /// Adds `value` to the back.
    pub fn push_back(&mut self, value: T) {
        if self.len == self.buf.len() {
            self.grow();
        }
        let slot = self.slot(self.len);
        self.buf[slot] = Some(value);
        self.len += 1;
    }

    /// Removes and returns the front element.
    pub fn pop_front(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let value = self.buf[self.head].take();
        self.head = (self.head + 1) % self.buf.len();
        self.len -= 1;
        value
    }

    /// Removes and returns the back element.
    pub fn pop_back(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        self.len -= 1;
        let slot = self.slot(self.len);
        self.buf[slot].take()
    }

    /// Returns a reference to the element at `index`, counting from the front.
    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            None
        } else {
            self.buf[self.slot(index)].as_ref()
        }
    }

    /// Returns a reference to the front element.
    pub fn front(&self) -> Option<&T> {
        self.get(0)
    }

    /// Returns a reference to the back element.
    pub fn back(&self) -> Option<&T> {
        self.len.checked_sub(1).and_then(|index| self.get(index))
    }

    /// Iterates over the elements from front to back.
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        (0..self.len).filter_map(move |index| self.get(index))
    }
}

impl<T> Default for Deque<T> {
    fn default() -> Self {
        Self::new()
    }
}
