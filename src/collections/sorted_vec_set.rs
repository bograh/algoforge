//! An ordered set of unique values, kept in a sorted `Vec`.
//!
//! The values live in a `Vec` in ascending order with no duplicates. Lookups
//! use binary search. Inserts and removes find their position with binary
//! search, then shift the tail of the vector to make room. Set operations walk
//! both sorted inputs together in a single merge pass, so they never need a
//! hash or a comparison sort.
//!
//! - Contains, insert position and remove position: O(log n) comparisons
//! - Insert and remove: O(n) element moves in the worst case
//! - Union, intersection and difference: O(n + m) comparisons
//! - Construction from an iterator: O(n log n) for the sort
//! - Space: O(n)

use std::cmp::Ordering;

/// An ordered set of unique values, backed by a sorted `Vec`.
///
/// # Examples
///
/// ```
/// use algoforge::collections::sorted_vec_set::SortedVecSet;
///
/// let mut set = SortedVecSet::new();
/// assert!(set.insert(5));
/// assert!(set.insert(2));
/// assert!(!set.insert(5));
/// assert_eq!(set.iter().copied().collect::<Vec<i32>>(), [2, 5]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortedVecSet<T> {
    items: Vec<T>,
}

impl<T: Ord> SortedVecSet<T> {
    /// Creates an empty set.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Adds `value`. Returns `false` if an equal value was already present.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::sorted_vec_set::SortedVecSet;
    ///
    /// let mut set = SortedVecSet::from(vec![1, 3]);
    /// assert!(set.insert(2));
    /// assert!(!set.insert(3));
    /// assert_eq!(set.len(), 3);
    /// ```
    pub fn insert(&mut self, value: T) -> bool {
        match self.items.binary_search(&value) {
            Ok(_) => false,
            Err(pos) => {
                self.items.insert(pos, value);
                true
            }
        }
    }

    /// Removes the value equal to `value`. Returns `true` if one was removed.
    pub fn remove(&mut self, value: &T) -> bool {
        match self.items.binary_search(value) {
            Ok(pos) => {
                self.items.remove(pos);
                true
            }
            Err(_) => false,
        }
    }

    /// Returns `true` if an equal value is in the set.
    pub fn contains(&self, value: &T) -> bool {
        self.items.binary_search(value).is_ok()
    }

    /// Removes and returns the smallest value.
    ///
    /// This shifts the remaining values, so it costs O(n).
    pub fn pop_first(&mut self) -> Option<T> {
        if self.items.is_empty() {
            return None;
        }
        Some(self.items.remove(0))
    }

    /// Removes and returns the largest value in O(1).
    pub fn pop_last(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Returns the smallest value.
    pub fn first(&self) -> Option<&T> {
        self.items.first()
    }

    /// Returns the largest value.
    pub fn last(&self) -> Option<&T> {
        self.items.last()
    }

    /// Iterates over the values in ascending order.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    /// Returns the values present in either set, in ascending order.
    pub fn union<'a>(&'a self, other: &'a Self) -> Vec<&'a T> {
        let (a, b) = (&self.items, &other.items);
        let mut out = Vec::with_capacity(a.len() + b.len());
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            match a[i].cmp(&b[j]) {
                Ordering::Less => {
                    out.push(&a[i]);
                    i += 1;
                }
                Ordering::Greater => {
                    out.push(&b[j]);
                    j += 1;
                }
                Ordering::Equal => {
                    out.push(&a[i]);
                    i += 1;
                    j += 1;
                }
            }
        }
        out.extend(a[i..].iter());
        out.extend(b[j..].iter());
        out
    }

    /// Returns the values present in both sets, in ascending order.
    pub fn intersection<'a>(&'a self, other: &'a Self) -> Vec<&'a T> {
        let (a, b) = (&self.items, &other.items);
        let mut out = Vec::new();
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            match a[i].cmp(&b[j]) {
                Ordering::Less => i += 1,
                Ordering::Greater => j += 1,
                Ordering::Equal => {
                    out.push(&a[i]);
                    i += 1;
                    j += 1;
                }
            }
        }
        out
    }

    /// Returns the values of this set that are missing from `other`, in ascending order.
    pub fn difference<'a>(&'a self, other: &'a Self) -> Vec<&'a T> {
        let mut out = Vec::new();
        let mut j = 0;
        for value in &self.items {
            while j < other.items.len() && other.items[j] < *value {
                j += 1;
            }
            if j == other.items.len() || other.items[j] != *value {
                out.push(value);
            }
        }
        out
    }

    /// Returns the number of values in the set.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if the set holds no values.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T: Ord> Default for SortedVecSet<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> From<Vec<T>> for SortedVecSet<T> {
    /// Builds a set from a vector, sorting it and dropping duplicates.
    fn from(mut items: Vec<T>) -> Self {
        items.sort();
        items.dedup();
        Self { items }
    }
}

impl<T: Ord> FromIterator<T> for SortedVecSet<T> {
    /// Collects values into a set, sorting them and dropping duplicates.
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from(iter.into_iter().collect::<Vec<T>>())
    }
}

impl<'a, T: Ord> IntoIterator for &'a SortedVecSet<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_keeps_order_and_rejects_duplicates() {
        let mut set = SortedVecSet::new();
        assert!(set.insert(5));
        assert!(set.insert(1));
        assert!(set.insert(3));
        assert!(!set.insert(3));
        assert_eq!(set.iter().copied().collect::<Vec<i32>>(), [1, 3, 5]);
        assert_eq!(set.len(), 3);
    }

    #[test]
    fn remove_and_contains() {
        let mut set: SortedVecSet<&str> = ["b", "a", "c"].into_iter().collect();
        assert!(set.contains(&"a"));
        assert!(set.remove(&"a"));
        assert!(!set.remove(&"a"));
        assert!(!set.contains(&"a"));
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn first_last_and_empty_set() {
        let mut set: SortedVecSet<u8> = SortedVecSet::new();
        assert!(set.is_empty());
        assert_eq!(set.first(), None);
        assert_eq!(set.last(), None);
        set.insert(7);
        set.insert(2);
        assert_eq!(set.first(), Some(&2));
        assert_eq!(set.last(), Some(&7));
    }

    #[test]
    fn collect_sorts_and_dedups_and_borrowing_iter_works() {
        let set: SortedVecSet<i32> = vec![4, 1, 4, 3, 1].into_iter().collect();
        let mut seen = Vec::new();
        for value in &set {
            seen.push(*value);
        }
        assert_eq!(seen, [1, 3, 4]);
    }

    #[test]
    fn set_operations_return_expected_values() {
        let a: SortedVecSet<i32> = [1, 2, 4, 6].into_iter().collect();
        let b: SortedVecSet<i32> = [2, 3, 6, 7].into_iter().collect();
        assert_eq!(a.union(&b), [&1, &2, &3, &4, &6, &7]);
        assert_eq!(a.intersection(&b), [&2, &6]);
        assert_eq!(a.difference(&b), [&1, &4]);
    }

    #[test]
    fn pop_first_and_pop_last_drain_in_order() {
        let mut set = SortedVecSet::from(vec![5, 2, 9]);
        assert_eq!(set.pop_first(), Some(2));
        assert_eq!(set.pop_last(), Some(9));
        assert_eq!(set.pop_first(), Some(5));
        assert_eq!(set.pop_first(), None);
        assert_eq!(set.pop_last(), None);
    }

    #[test]
    fn from_vec_removes_duplicates() {
        let set = SortedVecSet::from(vec![3, 3, 1]);
        assert_eq!(set.len(), 2);
        assert_eq!(set.first(), Some(&1));
    }
}
