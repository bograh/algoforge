//! Monotonic queue.

use std::collections::VecDeque;

/// A FIFO window that reports its maximum and minimum in constant time.
///
/// Values are kept in arrival order. Two candidate deques hold the absolute
/// indices of values that could still be the maximum or the minimum. The max
/// deque is decreasing in value from front to back and the min deque is
/// increasing, so the front of each deque is the answer.
#[derive(Debug, Clone)]
pub struct MonotonicQueue<T> {
    window: VecDeque<T>,
    max_candidates: VecDeque<usize>,
    min_candidates: VecDeque<usize>,
    head: usize,
}

impl<T: Ord> MonotonicQueue<T> {
    /// Creates an empty queue.
    pub fn new() -> Self {
        Self {
            window: VecDeque::new(),
            max_candidates: VecDeque::new(),
            min_candidates: VecDeque::new(),
            head: 0,
        }
    }

    /// Appends `value` to the back of the window.
    pub fn push(&mut self, value: T) {
        let index = self.head + self.window.len();
        while self
            .max_candidates
            .back()
            .is_some_and(|&back| self.get(back) <= &value)
        {
            self.max_candidates.pop_back();
        }
        while self
            .min_candidates
            .back()
            .is_some_and(|&back| self.get(back) >= &value)
        {
            self.min_candidates.pop_back();
        }
        self.max_candidates.push_back(index);
        self.min_candidates.push_back(index);
        self.window.push_back(value);
    }

    /// Removes and returns the oldest value in the window.
    pub fn pop_front(&mut self) -> Option<T> {
        let value = self.window.pop_front()?;
        if self.max_candidates.front() == Some(&self.head) {
            self.max_candidates.pop_front();
        }
        if self.min_candidates.front() == Some(&self.head) {
            self.min_candidates.pop_front();
        }
        self.head += 1;
        Some(value)
    }

    /// Returns the largest value in the window.
    pub fn max(&self) -> Option<&T> {
        self.max_candidates.front().map(|&index| self.get(index))
    }

    /// Returns the smallest value in the window.
    pub fn min(&self) -> Option<&T> {
        self.min_candidates.front().map(|&index| self.get(index))
    }

    /// Returns the number of values in the window.
    pub fn len(&self) -> usize {
        self.window.len()
    }

    /// Returns `true` if the window is empty.
    pub fn is_empty(&self) -> bool {
        self.window.is_empty()
    }

    /// Looks up the value stored at absolute position `index`.
    fn get(&self, index: usize) -> &T {
        &self.window[index - self.head]
    }
}

impl<T: Ord> Default for MonotonicQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns the maximum of every window of `k` consecutive values.
///
/// Returns an empty vector when `k` is zero or larger than the slice.
pub fn sliding_max<T: Ord + Clone>(values: &[T], k: usize) -> Vec<T> {
    if k == 0 || k > values.len() {
        return Vec::new();
    }
    let mut queue = MonotonicQueue::new();
    let mut out = Vec::with_capacity(values.len() - k + 1);
    for value in values {
        queue.push(value.clone());
        if queue.len() > k {
            queue.pop_front();
        }
        if queue.len() == k {
            out.extend(queue.max().cloned());
        }
    }
    out
}
