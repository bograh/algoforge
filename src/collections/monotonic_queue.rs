//! Monotonic queue.

use std::collections::VecDeque;

/// A FIFO window that reports its maximum and minimum.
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
        todo!()
    }

    /// Appends `value` to the back of the window.
    pub fn push(&mut self, _value: T) {
        todo!()
    }

    /// Removes and returns the oldest value in the window.
    pub fn pop_front(&mut self) -> Option<T> {
        todo!()
    }

    /// Returns the largest value in the window.
    pub fn max(&self) -> Option<&T> {
        todo!()
    }

    /// Returns the smallest value in the window.
    pub fn min(&self) -> Option<&T> {
        todo!()
    }

    /// Returns the number of values in the window.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the window is empty.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

/// Returns the maximum of every window of `k` consecutive values.
///
/// Returns an empty vector when `k` is zero or larger than the slice.
pub fn sliding_max<T: Ord + Clone>(_values: &[T], _k: usize) -> Vec<T> {
    todo!()
}
