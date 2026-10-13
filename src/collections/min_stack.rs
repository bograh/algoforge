//! Min stack.

/// A last-in, first-out stack that also reports its smallest value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinStack<T> {
    items: Vec<T>,
    /// Indices into `items` of the running minimums, bottom to top.
    /// The last entry points at the smallest value on the stack.
    min_positions: Vec<usize>,
}

impl<T> MinStack<T> {
    /// Creates an empty stack.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            min_positions: Vec::new(),
        }
    }

    /// Removes and returns the top value, or `None` if the stack is empty.
    pub fn pop(&mut self) -> Option<T> {
        let value = self.items.pop()?;
        // The popped value sat at the old last index, which is `items.len()` now.
        if self.min_positions.last() == Some(&self.items.len()) {
            self.min_positions.pop();
        }
        Some(value)
    }

    /// Returns a reference to the top value without removing it.
    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    /// Returns a reference to the smallest value on the stack, in O(1).
    pub fn min(&self) -> Option<&T> {
        self.min_positions
            .last()
            .map(|&position| &self.items[position])
    }

    /// Returns the number of values on the stack.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if the stack holds no values.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T: Ord> MinStack<T> {
    /// Pushes `value` onto the top of the stack.
    pub fn push(&mut self, value: T) {
        let is_min = match self.min_positions.last() {
            Some(&current) => value <= self.items[current],
            None => true,
        };
        if is_min {
            self.min_positions.push(self.items.len());
        }
        self.items.push(value);
    }
}

impl<T> Default for MinStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stack_has_no_minimum() {
        let stack: MinStack<i32> = MinStack::new();
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
        assert_eq!(stack.min(), None);
        assert_eq!(stack.peek(), None);
        let mut empty = MinStack::<i32>::default();
        assert_eq!(empty.pop(), None);
    }

    #[test]
    fn min_follows_pushes() {
        let mut stack = MinStack::new();
        stack.push(5);
        assert_eq!(stack.min(), Some(&5));
        stack.push(3);
        stack.push(8);
        assert_eq!(stack.min(), Some(&3));
        stack.push(4);
        assert_eq!(stack.min(), Some(&3));
        stack.push(1);
        assert_eq!(stack.min(), Some(&1));
        assert_eq!(stack.peek(), Some(&1));
    }

    #[test]
    fn pop_restores_the_previous_minimum() {
        let mut stack = MinStack::new();
        for value in [5, 2, 7] {
            stack.push(value);
        }
        assert_eq!(stack.pop(), Some(7));
        assert_eq!(stack.min(), Some(&2));
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.min(), Some(&5));
        assert_eq!(stack.len(), 1);
    }

    #[test]
    fn duplicate_minimums_are_tracked_per_copy() {
        let mut stack = MinStack::new();
        stack.push(2);
        stack.push(2);
        stack.push(9);
        assert_eq!(stack.pop(), Some(9));
        assert_eq!(stack.min(), Some(&2));
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.min(), Some(&2));
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.min(), None);
    }

    #[test]
    fn works_with_owned_strings() {
        let mut stack = MinStack::new();
        stack.push(String::from("pear"));
        stack.push(String::from("apple"));
        stack.push(String::from("fig"));
        assert_eq!(stack.min().map(String::as_str), Some("apple"));
        assert_eq!(stack.pop().as_deref(), Some("fig"));
        assert_eq!(stack.min().map(String::as_str), Some("apple"));
    }

    #[test]
    fn min_matches_a_scan_over_random_operations() {
        let mut state: u64 = 0x2545_F491_4F6C_DD1D;
        let mut stack = MinStack::new();
        let mut reference: Vec<u64> = Vec::new();
        for _ in 0..500 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            if state % 3 == 0 && !reference.is_empty() {
                assert_eq!(stack.pop(), reference.pop());
            } else {
                let value = state % 50;
                stack.push(value);
                reference.push(value);
            }
            assert_eq!(stack.min(), reference.iter().min());
            assert_eq!(stack.len(), reference.len());
        }
    }

    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    struct Weight(u32);

    #[test]
    fn works_with_values_that_are_not_clone() {
        let mut stack = MinStack::new();
        stack.push(Weight(4));
        stack.push(Weight(2));
        stack.push(Weight(6));
        assert_eq!(stack.min(), Some(&Weight(2)));
        assert_eq!(stack.pop(), Some(Weight(6)));
        assert_eq!(stack.pop(), Some(Weight(2)));
        assert_eq!(stack.min(), Some(&Weight(4)));
    }
}
