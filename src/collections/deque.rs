//! Double-ended queue.
//!
//! The elements sit in a ring of slots starting at `head`, so pushing or popping
//! at either end only moves `head` or updates the length. When the ring is full,
//! `grow` doubles it and copies the elements to the start of the new storage.
//! Because the capacity doubles, the copies are amortised over the pushes that
//! caused them.
//!
//! - `push_*`, `pop_*`, `front`, `back`, `get`: O(1) amortised
//! - `iter`: O(len)
//! - Space: O(len), with at most about twice as many slots as elements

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

    /// Creates an empty deque with `capacity` slots reserved. It still grows as needed.
    pub fn with_capacity(capacity: usize) -> Self {
        let mut buf = Vec::with_capacity(capacity);
        buf.resize_with(capacity, || None);
        Self {
            buf,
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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::deque::Deque;
    ///
    /// let mut deque = Deque::new();
    /// deque.push_back(2);
    /// deque.push_front(1);
    /// assert_eq!(deque.front(), Some(&1));
    /// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::deque::Deque;
    ///
    /// let mut deque = Deque::new();
    /// deque.push_back(1);
    /// deque.push_front(0);
    /// let values: Vec<i32> = deque.iter().copied().collect();
    /// assert_eq!(values, [0, 1]);
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        (0..self.len).filter_map(move |index| self.get(index))
    }
}

impl<T> Default for Deque<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_deque_returns_none_everywhere() {
        let mut deque: Deque<u8> = Deque::default();
        assert!(deque.is_empty());
        assert_eq!(deque.pop_front(), None);
        assert_eq!(deque.pop_back(), None);
        assert_eq!(deque.front(), None);
        assert_eq!(deque.back(), None);
        assert_eq!(deque.get(0), None);
    }

    #[test]
    fn queue_order_with_push_back_and_pop_front() {
        let mut deque = Deque::new();
        deque.push_back(1);
        deque.push_back(2);
        deque.push_back(3);
        assert_eq!(deque.pop_front(), Some(1));
        assert_eq!(deque.pop_front(), Some(2));
        assert_eq!(deque.len(), 1);
    }

    #[test]
    fn stack_order_at_the_front() {
        let mut deque = Deque::new();
        deque.push_front('a');
        deque.push_front('b');
        assert_eq!(deque.iter().copied().collect::<Vec<_>>(), ['b', 'a']);
        assert_eq!(deque.pop_front(), Some('b'));
        assert_eq!(deque.pop_back(), Some('a'));
    }

    #[test]
    fn both_ends_and_indexing() {
        let mut deque = Deque::new();
        deque.push_back(2);
        deque.push_front(1);
        deque.push_back(3);
        assert_eq!(deque.front(), Some(&1));
        assert_eq!(deque.back(), Some(&3));
        assert_eq!(deque.get(1), Some(&2));
        assert_eq!(deque.get(3), None);
    }

    #[test]
    fn growth_keeps_order_across_many_doublings() {
        let mut deque = Deque::new();
        for value in 0..1000 {
            deque.push_back(value);
        }
        for value in 1..=1000 {
            deque.push_front(-value);
        }
        let all: Vec<i32> = deque.iter().copied().collect();
        assert_eq!(all, (-1000..1000).collect::<Vec<_>>());
    }

    #[test]
    fn matches_std_vecdeque_under_random_operations() {
        let mut state: u64 = 42;
        let mut ours = Deque::new();
        let mut model = std::collections::VecDeque::new();
        for _ in 0..2000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let op = (state >> 33) % 4;
            let value = (state >> 40) as u32;
            match op {
                0 => {
                    ours.push_back(value);
                    model.push_back(value);
                }
                1 => {
                    ours.push_front(value);
                    model.push_front(value);
                }
                2 => assert_eq!(ours.pop_front(), model.pop_front()),
                _ => assert_eq!(ours.pop_back(), model.pop_back()),
            }
            assert_eq!(ours.len(), model.len());
        }
        let expected: Vec<u32> = model.into_iter().collect();
        assert_eq!(ours.iter().copied().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn with_capacity_behaves_like_new() {
        let mut deque = Deque::with_capacity(3);
        assert!(deque.is_empty());
        for value in 0..5 {
            deque.push_back(value);
        }
        deque.push_front(-1);
        assert_eq!(
            deque.iter().copied().collect::<Vec<_>>(),
            [-1, 0, 1, 2, 3, 4]
        );
        let mut empty: Deque<u8> = Deque::with_capacity(0);
        empty.push_front(7);
        assert_eq!(empty.front(), Some(&7));
    }
}
