//! Sorted vector set.

use std::cmp::Ordering;

/// An ordered set of unique values, backed by a sorted `Vec`.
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

impl<T: Ord> FromIterator<T> for SortedVecSet<T> {
    /// Collects values into a set, sorting them and dropping duplicates.
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut items: Vec<T> = iter.into_iter().collect();
        items.sort();
        items.dedup();
        Self { items }
    }
}

impl<'a, T: Ord> IntoIterator for &'a SortedVecSet<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}
