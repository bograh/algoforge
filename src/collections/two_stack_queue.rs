//! Queue built from two stacks.

/// A first-in, first-out queue implemented with two stacks.
///
/// New values go on `inbox`. When the front is needed and `outbox` is empty, the
/// whole inbox is moved across, which reverses it so the oldest value is on top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwoStackQueue<T> {
    inbox: Vec<T>,
    outbox: Vec<T>,
}

impl<T> TwoStackQueue<T> {
    /// Creates an empty queue.
    pub fn new() -> Self {
        Self {
            inbox: Vec::new(),
            outbox: Vec::new(),
        }
    }

    /// Adds `value` to the back of the queue.
    pub fn enqueue(&mut self, value: T) {
        self.inbox.push(value);
    }

    /// Removes and returns the front value, or `None` if the queue is empty.
    pub fn dequeue(&mut self) -> Option<T> {
        self.refill_outbox();
        self.outbox.pop()
    }

    /// Returns a reference to the front value without removing it.
    pub fn peek(&mut self) -> Option<&T> {
        self.refill_outbox();
        self.outbox.last()
    }

    /// Returns the number of values in the queue.
    pub fn len(&self) -> usize {
        self.inbox.len() + self.outbox.len()
    }

    /// Returns `true` if the queue holds no values.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Moves every value from the inbox to the outbox, if the outbox is empty.
    fn refill_outbox(&mut self) {
        if self.outbox.is_empty() {
            while let Some(value) = self.inbox.pop() {
                self.outbox.push(value);
            }
        }
    }
}

impl<T> Default for TwoStackQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}
