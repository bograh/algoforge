//! Binary heap.
//!
//! The heap is a complete binary tree stored level by level in a `Vec`. For the
//! element at index `i`, its children sit at `2i + 1` and `2i + 2` and its parent
//! at `(i - 1) / 2`. The max-heap invariant says no child is larger than its
//! parent, so the largest element is always at index 0.
//!
//! `push` appends and sifts the new element up. `pop` moves the last element to
//! the root and sifts it down, always swapping with the larger child. Building
//! from a vector heapifies bottom-up, which costs O(n) overall.
//!
//! - `push`, `pop`: O(log n)
//! - `peek`, `len`: O(1)
//! - `From<Vec<T>>`: O(n)
//! - `into_sorted_vec`: O(n log n)

/// A max-heap stored in a `Vec`, where each parent is at least as large as its
/// children.
#[derive(Debug, Clone)]
pub struct BinaryHeap<T> {
    data: Vec<T>,
}

impl<T> BinaryHeap<T> {
    /// Creates an empty heap.
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns `true` if the heap holds no elements.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Returns a reference to the largest element without removing it.
    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }
}

impl<T: Ord> BinaryHeap<T> {
    /// Adds `value` to the heap.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::binary_heap::BinaryHeap;
    ///
    /// let mut heap = BinaryHeap::new();
    /// heap.push(3);
    /// heap.push(7);
    /// assert_eq!(heap.pop(), Some(7));
    /// ```
    pub fn push(&mut self, value: T) {
        self.data.push(value);
        let last = self.data.len() - 1;
        self.sift_up(last);
    }

    /// Removes and returns the largest element.
    pub fn pop(&mut self) -> Option<T> {
        let last = self.data.pop()?;
        if self.data.is_empty() {
            return Some(last);
        }
        // Move the last element to the root, return the old root, and push the
        // moved element down to its place.
        let top = std::mem::replace(&mut self.data[0], last);
        self.sift_down(0);
        Some(top)
    }

    /// Consumes the heap and returns its elements in ascending order.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::binary_heap::BinaryHeap;
    ///
    /// let heap = BinaryHeap::from(vec![4, 1, 3, 2]);
    /// assert_eq!(heap.into_sorted_vec(), [1, 2, 3, 4]);
    /// ```
    pub fn into_sorted_vec(mut self) -> Vec<T> {
        let mut sorted = Vec::with_capacity(self.len());
        while let Some(top) = self.pop() {
            sorted.push(top);
        }
        sorted.reverse();
        sorted
    }

    /// Moves the element at `index` up while it is larger than its parent.
    fn sift_up(&mut self, mut index: usize) {
        while index > 0 {
            let parent = (index - 1) / 2;
            if self.data[index] <= self.data[parent] {
                break;
            }
            self.data.swap(index, parent);
            index = parent;
        }
    }

    /// Moves the element at `index` down while a child is larger than it.
    fn sift_down(&mut self, mut index: usize) {
        let len = self.data.len();
        loop {
            let left = 2 * index + 1;
            let right = left + 1;
            let mut largest = index;
            if left < len && self.data[left] > self.data[largest] {
                largest = left;
            }
            if right < len && self.data[right] > self.data[largest] {
                largest = right;
            }
            if largest == index {
                break;
            }
            self.data.swap(index, largest);
            index = largest;
        }
    }
}

impl<T> Default for BinaryHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> From<Vec<T>> for BinaryHeap<T> {
    /// Builds a heap in O(n) by sifting down every internal node, starting from the
    /// last one and working back to the root.
    fn from(data: Vec<T>) -> Self {
        let mut heap = Self { data };
        for index in (0..heap.data.len() / 2).rev() {
            heap.sift_down(index);
        }
        heap
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_heap() {
        let mut heap: BinaryHeap<i32> = BinaryHeap::default();
        assert!(heap.is_empty());
        assert_eq!(heap.len(), 0);
        assert_eq!(heap.peek(), None);
        assert_eq!(heap.pop(), None);
        assert!(heap.into_sorted_vec().is_empty());
    }

    #[test]
    fn pops_in_descending_order() {
        let mut heap = BinaryHeap::new();
        for value in [5, 1, 8, 3, 9, 2] {
            heap.push(value);
        }
        let mut popped = Vec::new();
        while let Some(value) = heap.pop() {
            popped.push(value);
        }
        assert_eq!(popped, [9, 8, 5, 3, 2, 1]);
    }

    #[test]
    fn peek_shows_max_without_removing() {
        let mut heap = BinaryHeap::new();
        heap.push(4);
        heap.push(7);
        assert_eq!(heap.peek(), Some(&7));
        assert_eq!(heap.len(), 2);
    }

    #[test]
    fn duplicates_are_kept() {
        let mut heap = BinaryHeap::new();
        for value in [2, 2, 2, 1] {
            heap.push(value);
        }
        assert_eq!(heap.into_sorted_vec(), [1, 2, 2, 2]);
    }

    #[test]
    fn into_sorted_vec_is_ascending() {
        let mut heap = BinaryHeap::new();
        for value in ["pear", "apple", "fig"] {
            heap.push(value);
        }
        assert_eq!(heap.into_sorted_vec(), ["apple", "fig", "pear"]);
    }

    #[test]
    fn matches_a_vector_model_under_random_operations() {
        let mut state: u64 = 7;
        let mut heap = BinaryHeap::new();
        let mut model: Vec<u32> = Vec::new();
        for _ in 0..1000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            if (state >> 60) % 3 == 0 && !model.is_empty() {
                let max_index = (0..model.len()).max_by_key(|&i| model[i]).unwrap_or(0);
                let expected = model.swap_remove(max_index);
                assert_eq!(heap.pop(), Some(expected));
            } else {
                let value = (state >> 32) as u32;
                model.push(value);
                heap.push(value);
            }
            assert_eq!(heap.len(), model.len());
            assert_eq!(heap.peek(), model.iter().max());
        }
    }

    #[test]
    fn from_vec_heapifies_to_the_same_order_as_pushes() {
        let values = vec![3, 14, 15, 9, 26, 5, 35];
        let mut pushed = BinaryHeap::new();
        for &value in &values {
            pushed.push(value);
        }
        let heapified = BinaryHeap::from(values);
        assert_eq!(heapified.peek(), Some(&35));
        assert_eq!(heapified.into_sorted_vec(), pushed.into_sorted_vec());
    }

    #[test]
    fn from_empty_and_single_vectors() {
        let empty: BinaryHeap<u8> = BinaryHeap::from(Vec::new());
        assert!(empty.is_empty());
        let single = BinaryHeap::from(vec![4]);
        assert_eq!(single.peek(), Some(&4));
    }
}
