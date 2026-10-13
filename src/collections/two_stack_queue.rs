//! A first-in, first-out queue built from two stacks.
//!
//! Values are pushed onto an inbox stack. When the front is needed and the outbox
//! stack is empty, the inbox is popped into the outbox, which reverses the order so
//! the oldest value sits on top. Each value crosses between the stacks at most
//! once, so queue operations are amortised O(1) even though a single dequeue can
//! move many values.
//!
//! - Enqueue, dequeue and peek: O(1) amortised, O(n) for the transfer
//! - Space: O(n)

/// A first-in, first-out queue implemented with two stacks.
///
/// # Examples
///
/// ```
/// use algoforge::collections::two_stack_queue::TwoStackQueue;
///
/// let mut queue = TwoStackQueue::new();
/// queue.enqueue("first");
/// queue.enqueue("second");
/// assert_eq!(queue.dequeue(), Some("first"));
/// assert_eq!(queue.peek(), Some(&"second"));
/// ```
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
    ///
    /// The front is either the top of `outbox` or, when that is empty, the bottom of
    /// `inbox`, so no values need to move.
    pub fn peek(&self) -> Option<&T> {
        match self.outbox.last() {
            Some(front) => Some(front),
            None => self.inbox.first(),
        }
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

impl<T> Extend<T> for TwoStackQueue<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for value in iter {
            self.enqueue(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_queue() {
        let mut queue: TwoStackQueue<i32> = TwoStackQueue::new();
        assert!(queue.is_empty());
        assert_eq!(queue.dequeue(), None);
        assert_eq!(queue.peek(), None);
    }

    #[test]
    fn values_come_out_in_arrival_order() {
        let mut queue = TwoStackQueue::new();
        for value in 1..=4 {
            queue.enqueue(value);
        }
        let drained: Vec<i32> = std::iter::from_fn(|| queue.dequeue()).collect();
        assert_eq!(drained, [1, 2, 3, 4]);
    }

    #[test]
    fn interleaved_operations_keep_fifo_order() {
        let mut queue = TwoStackQueue::new();
        queue.enqueue('a');
        queue.enqueue('b');
        assert_eq!(queue.dequeue(), Some('a'));
        queue.enqueue('c');
        assert_eq!(queue.dequeue(), Some('b'));
        assert_eq!(queue.dequeue(), Some('c'));
        assert_eq!(queue.dequeue(), None);
    }

    #[test]
    fn peek_shows_the_front_without_removing_it() {
        let mut queue = TwoStackQueue::new();
        queue.enqueue(10);
        queue.enqueue(20);
        assert_eq!(queue.peek(), Some(&10));
        assert_eq!(queue.len(), 2);
    }

    #[test]
    fn len_counts_both_stacks() {
        let mut queue = TwoStackQueue::default();
        queue.enqueue(1);
        queue.enqueue(2);
        queue.dequeue();
        queue.enqueue(3);
        assert_eq!(queue.len(), 2);
    }

    #[test]
    fn peek_is_correct_across_both_stacks() {
        let mut queue = TwoStackQueue::new();
        queue.enqueue(1);
        queue.enqueue(2);
        assert_eq!(queue.dequeue(), Some(1));
        queue.enqueue(3);
        // 2 is still in the outbox, 3 is in the inbox.
        assert_eq!(queue.peek(), Some(&2));
        queue.dequeue();
        // Now the outbox is empty and 3 is the only value, held in the inbox.
        assert_eq!(queue.peek(), Some(&3));
    }

    #[test]
    fn extend_appends_in_order() {
        let mut queue = TwoStackQueue::new();
        queue.extend(["x", "y"]);
        assert_eq!(queue.dequeue(), Some("x"));
        assert_eq!(queue.dequeue(), Some("y"));
    }
}
