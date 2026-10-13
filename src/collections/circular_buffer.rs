//! Circular buffer.
//!
//! A ring of `capacity` slots with an index `head` for the oldest element and a
//! count `len`. Element `k` from the front lives at `(head + k) % capacity`, so
//! push and pop only move indices and never shift data. When the buffer is full,
//! a push replaces the element at `head` and advances `head`, which evicts the
//! oldest value and returns it to the caller.
//!
//! - Push, pop, front and get: O(1)
//! - Iteration: O(len)
//! - Space: O(capacity), allocated once in `new`
//! - Capacity 0 is valid: every push hands back the value it was given

/// A fixed-capacity queue stored in a ring. When full, pushing overwrites the
/// oldest element.
#[derive(Debug, Clone)]
pub struct CircularBuffer<T> {
    slots: Vec<Option<T>>,
    head: usize,
    len: usize,
}

impl<T> CircularBuffer<T> {
    /// Creates an empty buffer that holds at most `capacity` elements.
    pub fn new(capacity: usize) -> Self {
        let mut slots = Vec::with_capacity(capacity);
        slots.resize_with(capacity, || None);
        Self {
            slots,
            head: 0,
            len: 0,
        }
    }

    /// Returns the maximum number of elements the buffer can hold.
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// Returns the number of elements currently stored.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the buffer holds no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns `true` if the buffer holds `capacity` elements.
    pub fn is_full(&self) -> bool {
        self.len == self.capacity()
    }

    /// Appends `value` at the back. If the buffer is full, the oldest element is
    /// removed and returned.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::circular_buffer::CircularBuffer;
    ///
    /// let mut buffer = CircularBuffer::new(2);
    /// assert_eq!(buffer.push("a"), None);
    /// assert_eq!(buffer.push("b"), None);
    /// assert_eq!(buffer.push("c"), Some("a"));
    /// ```
    pub fn push(&mut self, value: T) -> Option<T> {
        let capacity = self.capacity();
        if capacity == 0 {
            return Some(value);
        }
        if self.is_full() {
            // The slot at `head` holds the oldest element; it becomes the newest.
            let evicted = self.slots[self.head].replace(value);
            self.head = (self.head + 1) % capacity;
            evicted
        } else {
            let tail = (self.head + self.len) % capacity;
            self.slots[tail] = Some(value);
            self.len += 1;
            None
        }
    }

    /// Removes and returns the oldest element.
    pub fn pop_front(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let value = self.slots[self.head].take();
        self.head = (self.head + 1) % self.capacity();
        self.len -= 1;
        value
    }

    /// Returns a reference to the oldest element.
    pub fn front(&self) -> Option<&T> {
        if self.is_empty() {
            None
        } else {
            self.slots[self.head].as_ref()
        }
    }

    /// Returns a reference to the element at `index`, counting from the oldest.
    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            return None;
        }
        self.slots[(self.head + index) % self.capacity()].as_ref()
    }

    /// Removes every element. The capacity is unchanged.
    pub fn clear(&mut self) {
        self.slots.fill_with(|| None);
        self.head = 0;
        self.len = 0;
    }

    /// Iterates over the elements from oldest to newest.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::circular_buffer::CircularBuffer;
    ///
    /// let mut buffer = CircularBuffer::new(3);
    /// buffer.push(1);
    /// buffer.push(2);
    /// let values: Vec<i32> = buffer.iter().copied().collect();
    /// assert_eq!(values, [1, 2]);
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        (0..self.len)
            .filter_map(move |offset| self.slots[(self.head + offset) % self.capacity()].as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_buffer_is_empty() {
        let mut buffer: CircularBuffer<i32> = CircularBuffer::new(3);
        assert!(buffer.is_empty());
        assert!(!buffer.is_full());
        assert_eq!(buffer.len(), 0);
        assert_eq!(buffer.capacity(), 3);
        assert_eq!(buffer.front(), None);
        assert_eq!(buffer.pop_front(), None);
    }

    #[test]
    fn keeps_insertion_order() {
        let mut buffer = CircularBuffer::new(4);
        buffer.push(1);
        buffer.push(2);
        buffer.push(3);
        assert_eq!(buffer.iter().copied().collect::<Vec<_>>(), [1, 2, 3]);
        assert_eq!(buffer.front(), Some(&1));
    }

    #[test]
    fn full_buffer_overwrites_oldest() {
        let mut buffer = CircularBuffer::new(2);
        assert_eq!(buffer.push('a'), None);
        assert_eq!(buffer.push('b'), None);
        assert!(buffer.is_full());
        assert_eq!(buffer.push('c'), Some('a'));
        assert_eq!(buffer.iter().copied().collect::<Vec<_>>(), ['b', 'c']);
    }

    #[test]
    fn wraps_around_after_pops() {
        let mut buffer = CircularBuffer::new(3);
        for value in 0..3 {
            buffer.push(value);
        }
        assert_eq!(buffer.pop_front(), Some(0));
        assert_eq!(buffer.pop_front(), Some(1));
        buffer.push(3);
        buffer.push(4);
        assert_eq!(buffer.iter().copied().collect::<Vec<_>>(), [2, 3, 4]);
        assert_eq!(buffer.pop_front(), Some(2));
        assert_eq!(buffer.pop_front(), Some(3));
        assert_eq!(buffer.pop_front(), Some(4));
        assert_eq!(buffer.pop_front(), None);
    }

    #[test]
    fn zero_capacity_hands_back_every_value() {
        let mut buffer = CircularBuffer::new(0);
        assert_eq!(buffer.push(9), Some(9));
        assert!(buffer.is_empty());
        assert!(buffer.is_full());
    }

    #[test]
    fn matches_a_simple_model_under_mixed_operations() {
        let capacity = 5;
        let mut buffer = CircularBuffer::new(capacity);
        let mut model: Vec<u32> = Vec::new();
        for step in 0..200u32 {
            if step % 3 == 0 {
                let expected = if model.is_empty() {
                    None
                } else {
                    Some(model.remove(0))
                };
                assert_eq!(buffer.pop_front(), expected);
            } else {
                let evicted = if model.len() == capacity {
                    Some(model.remove(0))
                } else {
                    None
                };
                model.push(step);
                assert_eq!(buffer.push(step), evicted);
            }
            assert_eq!(buffer.iter().copied().collect::<Vec<_>>(), model);
        }
    }

    #[test]
    fn get_counts_from_the_oldest_element() {
        let mut buffer = CircularBuffer::new(3);
        for value in [10, 20, 30, 40] {
            buffer.push(value);
        }
        assert_eq!(buffer.get(0), Some(&20));
        assert_eq!(buffer.get(2), Some(&40));
        assert_eq!(buffer.get(3), None);
    }

    #[test]
    fn clear_empties_and_keeps_capacity() {
        let mut buffer = CircularBuffer::new(2);
        buffer.push(1);
        buffer.push(2);
        buffer.clear();
        assert!(buffer.is_empty());
        assert_eq!(buffer.capacity(), 2);
        assert_eq!(buffer.push(3), None);
        assert_eq!(buffer.iter().copied().collect::<Vec<_>>(), [3]);
    }
}
