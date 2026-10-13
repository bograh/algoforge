//! A FIFO window with constant-time maximum and minimum.
//!
//! Values are stored in arrival order in a `VecDeque`. Alongside it, two
//! candidate deques hold the absolute positions of values that could still be
//! the largest or the smallest value in the window. Pushing a value drops the
//! candidates it dominates from the back of each deque, so the max deque stays
//! decreasing and the min deque stays increasing. The answer is always at the
//! front of its deque. Popping the oldest value also drops it from a candidate
//! deque when it sits at the front.
//!
//! Every position is pushed and popped at most once per deque, which gives
//! amortised O(1) work per operation. The sliding window maximum and minimum
//! use the same queue to read every window in a single pass.
//!
//! - Push and pop_front: O(1) amortised
//! - Max, min, len and is_empty: O(1)
//! - sliding_max and sliding_min: O(n) time for n values
//! - Space: O(w) for a window of w values, plus the output vector

use std::collections::VecDeque;

/// A FIFO window that reports its maximum and minimum in constant time.
///
/// Values are kept in arrival order. Two candidate deques hold the absolute
/// indices of values that could still be the maximum or the minimum. The max
/// deque is decreasing in value from front to back and the min deque is
/// increasing, so the front of each deque is the answer.
///
/// # Examples
///
/// ```
/// use algoforge::collections::monotonic_queue::MonotonicQueue;
///
/// let mut queue = MonotonicQueue::new();
/// queue.push(4);
/// queue.push(9);
/// queue.push(2);
/// assert_eq!(queue.max(), Some(&9));
/// assert_eq!(queue.pop_front(), Some(4));
/// assert_eq!(queue.min(), Some(&2));
/// ```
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
///
/// # Examples
///
/// ```
/// use algoforge::collections::monotonic_queue::sliding_max;
///
/// let values = [1, 3, -1, -3, 5, 3, 6, 7];
/// assert_eq!(sliding_max(&values, 3), [3, 3, 5, 5, 6, 7]);
/// ```
pub fn sliding_max<T: Ord + Clone>(values: &[T], k: usize) -> Vec<T> {
    sliding_extreme(values, k, MonotonicQueue::max)
}

/// Returns the minimum of every window of `k` consecutive values.
///
/// Returns an empty vector when `k` is zero or larger than the slice.
pub fn sliding_min<T: Ord + Clone>(values: &[T], k: usize) -> Vec<T> {
    sliding_extreme(values, k, MonotonicQueue::min)
}

/// Slides a window of `k` values across `values`, reading each window's extreme
/// with `pick`.
fn sliding_extreme<T: Ord + Clone>(
    values: &[T],
    k: usize,
    pick: fn(&MonotonicQueue<T>) -> Option<&T>,
) -> Vec<T> {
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
            out.extend(pick(&queue).cloned());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pseudo_random(seed: u64, count: usize) -> Vec<i64> {
        let mut state = seed;
        (0..count)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                ((state >> 33) % 1000) as i64
            })
            .collect()
    }

    #[test]
    fn empty_queue_has_no_extremes() {
        let mut queue: MonotonicQueue<i32> = MonotonicQueue::new();
        assert!(queue.is_empty());
        assert_eq!(queue.max(), None);
        assert_eq!(queue.min(), None);
        assert_eq!(queue.pop_front(), None);
    }

    #[test]
    fn max_and_min_follow_the_window() {
        let mut queue = MonotonicQueue::new();
        for value in [3, 1, 4, 1, 5] {
            queue.push(value);
        }
        assert_eq!(queue.max(), Some(&5));
        assert_eq!(queue.min(), Some(&1));
        assert_eq!(queue.pop_front(), Some(3));
        assert_eq!(queue.pop_front(), Some(1));
        assert_eq!(queue.max(), Some(&5));
        assert_eq!(queue.min(), Some(&1));
        assert_eq!(queue.pop_front(), Some(4));
        assert_eq!(queue.pop_front(), Some(1));
        assert_eq!(queue.min(), Some(&5));
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn sliding_max_known_example() {
        let values = [1, 3, -1, -3, 5, 3, 6, 7];
        assert_eq!(sliding_max(&values, 3), [3, 3, 5, 5, 6, 7]);
    }

    #[test]
    fn sliding_max_handles_degenerate_sizes() {
        let values = [4, 8, 2];
        assert!(sliding_max(&values, 0).is_empty());
        assert!(sliding_max(&values, 4).is_empty());
        assert_eq!(sliding_max(&values, 3), [8]);
        assert!(sliding_max::<i32>(&[], 1).is_empty());
    }

    #[test]
    fn sliding_max_matches_naive_windows() {
        let values = pseudo_random(42, 300);
        for k in 1..=10 {
            let expected: Vec<i64> = values
                .windows(k)
                .map(|window| *window.iter().max().unwrap())
                .collect();
            assert_eq!(sliding_max(&values, k), expected, "k = {k}");
        }
    }

    #[test]
    fn sliding_min_known_example() {
        let values = [1, 3, -1, -3, 5, 3, 6, 7];
        assert_eq!(sliding_min(&values, 3), [-1, -3, -3, -3, 3, 3]);
    }

    #[test]
    fn sliding_min_matches_naive_windows() {
        let values = pseudo_random(7, 300);
        for k in 1..=10 {
            let expected: Vec<i64> = values
                .windows(k)
                .map(|window| *window.iter().min().unwrap())
                .collect();
            assert_eq!(sliding_min(&values, k), expected, "k = {k}");
        }
    }
}
