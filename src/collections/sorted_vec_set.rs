//! Sorted vector set.

/// An ordered set of unique values, backed by a sorted `Vec`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortedVecSet<T> {
    items: Vec<T>,
}

impl<T: Ord> SortedVecSet<T> {
    /// Creates an empty set.
    pub fn new() -> Self {
        todo!()
    }

    /// Adds `value`. Returns `false` if an equal value was already present.
    pub fn insert(&mut self, _value: T) -> bool {
        todo!()
    }

    /// Removes the value equal to `value`. Returns `true` if one was removed.
    pub fn remove(&mut self, _value: &T) -> bool {
        todo!()
    }

    /// Returns `true` if an equal value is in the set.
    pub fn contains(&self, _value: &T) -> bool {
        todo!()
    }

    /// Returns the smallest value.
    pub fn first(&self) -> Option<&T> {
        todo!()
    }

    /// Returns the largest value.
    pub fn last(&self) -> Option<&T> {
        todo!()
    }

    /// Iterates over the values in ascending order.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        todo!()
    }

    /// Returns the values present in either set, in ascending order.
    pub fn union<'a>(&'a self, _other: &'a Self) -> Vec<&'a T> {
        todo!()
    }

    /// Returns the values present in both sets, in ascending order.
    pub fn intersection<'a>(&'a self, _other: &'a Self) -> Vec<&'a T> {
        todo!()
    }

    /// Returns the values of this set that are missing from `other`, in ascending order.
    pub fn difference<'a>(&'a self, _other: &'a Self) -> Vec<&'a T> {
        todo!()
    }

    /// Returns the number of values in the set.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the set holds no values.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
